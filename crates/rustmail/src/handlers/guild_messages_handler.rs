use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::errors::*;
use crate::prelude::modules::*;
use crate::prelude::notices::*;
use crate::prelude::utils::*;
use serenity::all::{GuildId, MessageId, UserId};
use serenity::{
    all::{ChannelId, Context, EventHandler, Message, MessageUpdateEvent},
    async_trait,
};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};
use std::{collections::HashMap, sync::Arc};

static SUPPRESSED_DELETES: LazyLock<Mutex<HashSet<u64>>> =
    LazyLock::new(|| Mutex::new(HashSet::new()));

#[derive(Clone)]
pub struct GuildMessagesHandler {
    pub config: Arc<Config>,
    pub registry: Arc<CommandRegistry>,
    pub maintenance_mode: Arc<AtomicBool>,
}

impl GuildMessagesHandler {
    pub fn new(
        config: &Config,
        registry: Arc<CommandRegistry>,
        maintenance_mode: Arc<AtomicBool>,
    ) -> Self {
        Self {
            config: Arc::new(config.clone()),
            registry,
            maintenance_mode,
        }
    }

    async fn receive_dm(&self, ctx: &Context, msg: &Message) -> Result<(), Undelivered> {
        if !is_written_by_a_user(msg) {
            return Ok(());
        }
        if self.maintenance_mode.load(Ordering::Relaxed) {
            return Err(Undelivered::UnderMaintenance);
        }
        manage_incoming_message(ctx, msg, &self.config).await
    }
}

async fn manage_incoming_message(
    ctx: &Context,
    msg: &Message,
    config: &Config,
) -> Result<(), Undelivered> {
    refuse_what_cannot_be_forwarded(msg)?;
    let pool = config
        .db_pool
        .as_ref()
        .ok_or_else(database_connection_failed)?;

    let user_key = msg.author.id.get();
    let user_mutex = get_thread_lock(config, user_key);
    let guard = user_mutex.lock().await;

    let open_ticket = get_thread_channel_by_user_id(msg.author.id, pool).await?;
    if let Some(channel_id_str) = open_ticket {
        let channel_id = ticket_channel_id(&channel_id_str)?;

        send_to_thread(ctx, channel_id, msg, config, false).await?;

        if let Some(thread) = ok_or_logged(fetch_thread(pool, &channel_id_str).await)
            && let Some(true) = ok_or_logged(delete_scheduled_closure(&thread.id, pool).await)
        {
            let _ = MessageBuilder::system_message(ctx, config)
                .translated_content(
                    "close.auto_canceled_on_message",
                    None,
                    Some(msg.author.id),
                    None,
                )
                .await
                .to_channel(channel_id)
                .send(true)
                .await;
        }
    } else {
        if !is_community_member(ctx, config, msg.author.id).await? {
            return Err(Undelivered::OutsideTheCommunity);
        }
        if maybe_start_category_selection(ctx, config, msg).await {
            drop(guard);
            return Ok(());
        }
        create_channel(ctx, msg, config).await?;
    }

    drop(guard);
    Ok(())
}

#[async_trait]
impl EventHandler for GuildMessagesHandler {
    async fn message(&self, ctx: Context, msg: Message) {
        if msg.guild_id.is_none() {
            if let Err(undelivered) = self.receive_dm(&ctx, &msg).await {
                reply_to(&ctx.http, &self.config, &msg, &undelivered.notice()).await;
            }
            return;
        }

        if let Some((command_name, args)) =
            split_text_command(&msg.content, &self.config.command.prefix)
        {
            if let Some(guild_id) = msg.guild_id
                && !is_staff_member(&ctx, &self.config, guild_id, msg.author.id).await
            {
                return;
            }

            if self.maintenance_mode.load(Ordering::Relaxed)
                && !is_bot_admin(&ctx, &self.config, msg.guild_id, msg.author.id).await
            {
                Invocation::text(ctx, msg)
                    .reply_error(
                        &self.config,
                        &ModmailError::Command(CommandError::UnderMaintenance),
                    )
                    .await;
                return;
            }

            if let Some(command) = self.registry.text(command_name) {
                let invocation = Invocation::text(ctx.clone(), msg.clone());
                let result = match command.read_text(args) {
                    Ok(run) => run(&invocation, &self.config).await,
                    Err(error) => Err(error),
                };
                if let Err(error) = result {
                    invocation.reply_error(&self.config, &error).await;
                }
            }
            return;
        }

        if let Some(guild_id) = msg.guild_id {
            let staff_guild_id = self.config.bot.get_staff_guild_id();
            if guild_id.get() == staff_guild_id
                && !msg.author.bot
                && let Some(pool) = &self.config.db_pool
            {
                let channel_id_str = msg.channel_id.to_string();
                if let Some(_thread) =
                    found_or_logged(get_thread_by_channel_id(&channel_id_str, pool).await)
                    && let Err(e) =
                        insert_internal_message(&ctx, &msg, &_thread.id, pool, &self.config).await
                {
                    eprintln!("Failed to record internal message: {}", e);
                }
            }
        }
        return;
    }

    async fn message_delete(
        &self,
        ctx: Context,
        _channel_id: ChannelId,
        deleted_message_id: MessageId,
        _guild_id: Option<GuildId>,
    ) {
        {
            let mut suppressed = SUPPRESSED_DELETES.lock().unwrap();
            if suppressed.remove(&deleted_message_id.get()) {
                return;
            }
        }
        let pool = match &self.config.db_pool {
            Some(p) => p,
            None => return,
        };

        let message_entry =
            match get_thread_message_by_message_id(&deleted_message_id.to_string(), pool).await {
                Ok(m) => m,
                Err(_) => return,
            };

        let thread_opt =
            get_thread_by_user_id(UserId::new(message_entry.user_id as u64), pool).await;
        let thread = match thread_opt {
            Some(t) => t,
            None => return,
        };

        if self.config.logs.show_log_on_delete {
            let guild_id = self.config.bot.get_community_guild_id();
            let mut params = HashMap::new();

            params.insert(
                "content".to_string(),
                format!("`{}`", message_entry.content.clone()),
            );
            params.insert(
                "userid".to_string(),
                format!("<@{}>", message_entry.user_id),
            );

            let is_staff_message = message_entry.message_number.is_some();
            let key = if is_staff_message {
                "delete.removed_by_staff"
            } else {
                "delete.removed_by_user"
            };

            let _ = MessageBuilder::system_message(&ctx, &self.config)
                .translated_content(
                    key,
                    Some(&params),
                    Some(UserId::new(message_entry.user_id as u64)),
                    Some(guild_id),
                )
                .await
                .to_channel(ChannelId::new(
                    thread.channel_id.parse::<u64>().unwrap_or(0),
                ))
                .send(true)
                .await;
        }

        if let Some(num) = message_entry.message_number {
            let _ = update_message_numbers_after_deletion(&thread.channel_id, num, pool).await;
        }

        let _ = delete_message(&deleted_message_id.to_string(), pool).await;
    }

    async fn message_delete_bulk(
        &self,
        ctx: Context,
        channel_id: ChannelId,
        multiple_deleted_messages_ids: Vec<MessageId>,
        guild_id: Option<GuildId>,
    ) {
        let futures: Vec<_> = multiple_deleted_messages_ids
            .into_iter()
            .map(|mid| self.message_delete(ctx.clone(), channel_id, mid, guild_id))
            .collect();

        futures::future::join_all(futures).await;
    }

    async fn message_update(
        &self,
        ctx: Context,
        old_if_available: Option<Message>,
        _new: Option<Message>,
        event: MessageUpdateEvent,
    ) {
        match event.author {
            Some(user) => {
                if user.bot {
                    return;
                }
            }
            None => {
                eprintln!("Message update event without author");
                return;
            }
        };

        if let Some(_channel_id) = event
            .channel_id
            .to_channel(&ctx.http)
            .await
            .ok()
            .and_then(|channel| channel.private())
        {
            let pool = match &self.config.db_pool {
                Some(p) => p,
                None => return,
            };

            let message = match get_thread_message_by_dm_message_id(event.id, pool).await {
                Ok(message) => message,
                Err(e) => {
                    eprintln!("Failed to get thread message by DM message ID: {}", e);
                    return;
                }
            };

            if let Some(thread) =
                get_thread_by_user_id(UserId::new(message.user_id as u64), pool).await
                && let Some(content) = event.content
            {
                let inbox_builder = MessageBuilder::user_message(
                    &ctx,
                    &self.config,
                    UserId::new(message.user_id as u64),
                    message.user_name,
                )
                .content(content.clone());
                let edit_msg = inbox_builder.build_edit_message().await;

                let channel_id_parse = match thread.channel_id.parse::<u64>() {
                    Ok(id) => ChannelId::new(id),
                    Err(e) => {
                        eprintln!("Failed to parse channel ID: {}", e);
                        return;
                    }
                };

                if let Some(inbox_message_id) = message.inbox_message_id {
                    let Ok(inbox_id) = inbox_message_id.parse::<u64>() else {
                        eprintln!("Invalid inbox message id: {}", inbox_message_id);
                        return;
                    };
                    if let Err(e) = channel_id_parse
                        .edit_message(&ctx.http, MessageId::new(inbox_id), edit_msg)
                        .await
                    {
                        eprintln!("Failed to edit mirrored staff message: {}", e);
                        return;
                    }

                    if self.config.logs.show_log_on_edit {
                        let old_content: String = if let Some(old) = old_if_available {
                            old.content
                        } else {
                            String::new()
                        };
                        let before = if old_content.is_empty() {
                            "`(inconnu)`".to_string()
                        } else {
                            format!("`{}`", old_content)
                        };
                        let after = format!("`{}`", content.clone());

                        let guild_id = self.config.bot.get_community_guild_id();
                        let message_link = format!(
                            "https://discord.com/channels/{}/{}/{}",
                            guild_id,
                            channel_id_parse.get(),
                            inbox_message_id
                        );

                        let mut params = HashMap::new();
                        params.insert("before".to_string(), before);
                        params.insert("after".to_string(), after);
                        params.insert("link".to_string(), message_link);

                        let _ = MessageBuilder::system_message(&ctx, &self.config)
                            .translated_content(
                                "edit.modification_from_user",
                                Some(&params),
                                Some(UserId::new(message.user_id as u64)),
                                Some(guild_id),
                            )
                            .await
                            .to_channel(channel_id_parse)
                            .send(true)
                            .await;
                    }

                    let _ = update_message_content(&inbox_message_id, &content, pool).await;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::*;
    use axum::Router;
    use serde_json::{Value, json};
    use std::sync::atomic::Ordering;

    const FILE_TOO_LARGE: &str = "**🚫 Your message was not sent: a file is over 8 MB.**\nSend a smaller file, or a link to it.";

    fn file_of(size: u32) -> Value {
        json!({
            "id": unique_id().to_string(),
            "filename": "video.mp4",
            "size": size,
            "url": "http://127.0.0.1:9/video.mp4",
            "proxy_url": "http://127.0.0.1:9/video.mp4",
        })
    }

    #[tokio::test]
    async fn a_user_is_told_once_without_the_cause_that_their_message_was_not_delivered() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        bot.discord.delete_channel(ticket);

        let lost = bot.receive_dm(user_id, "hello").await;

        assert_eq!(bot.texts_sent_to(user_id), [NOT_DELIVERED]);
        let notice = &bot.messages_sent_to(user_id)[0];
        assert_eq!(
            notice["message_reference"]["message_id"],
            json!(lost.to_string())
        );
        let footer = notice["embeds"][0]["footer"]["text"].as_str();
        let code = footer.and_then(|footer| footer.strip_prefix("Code "));
        assert_eq!(code.map(str::len), Some(5));
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn an_undelivered_message_is_told_in_the_language_of_the_server() {
        let mut bot = Bot::start().await;
        bot.config.language.default_language = "fr".to_string();
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        bot.discord.delete_channel(ticket);

        bot.receive_dm(user_id, "bonjour").await;

        assert_eq!(
            bot.texts_sent_to(user_id),
            [
                "**❌ Votre message n'est pas parvenu à l'équipe.**\nRenvoyez-le dans quelques minutes. Si cela se reproduit, donnez ce code à l'équipe."
            ]
        );
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_told_that_their_message_was_not_sent_during_maintenance() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        bot.maintenance_mode.store(true, Ordering::Relaxed);

        let lost = bot.receive_dm(user_id, "hello").await;

        assert!(bot.texts_in(ticket).is_empty());
        assert_eq!(
            bot.texts_sent_to(user_id),
            [
                "**🚫 Your message was not sent: support is under maintenance.**\nSend it again later."
            ]
        );
        assert_eq!(
            bot.messages_sent_to(user_id)[0]["message_reference"]["message_id"],
            json!(lost.to_string())
        );
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_bot_gets_no_answer_during_maintenance() {
        let bot = Bot::start().await;
        let other_bot = bot.discord.add_member(&[]);
        let mut author = user(other_bot);
        author["bot"] = json!(true);
        bot.maintenance_mode.store(true, Ordering::Relaxed);

        bot.receive_dm_with(other_bot, json!({ "content": "beep", "author": author }))
            .await;

        assert!(bot.texts_sent_to(other_bot).is_empty());
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_told_that_their_message_was_not_sent_because_of_a_large_file() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        let video = file_of(8 * 1024 * 1024 + 1);

        let lost = bot
            .receive_dm_with(
                user_id,
                json!({ "content": "look", "attachments": [video] }),
            )
            .await;

        assert!(bot.texts_in(ticket).is_empty());
        assert_eq!(bot.texts_sent_to(user_id), [FILE_TOO_LARGE]);
        assert_eq!(
            bot.messages_sent_to(user_id)[0]["message_reference"]["message_id"],
            json!(lost.to_string())
        );
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_large_file_is_refused_before_a_category_is_asked_for() {
        let bot = Bot::start().await;
        bot.offer_category("Billing").await;
        let user_id = bot.discord.add_member(&[]);
        let video = file_of(8 * 1024 * 1024 + 1);

        bot.receive_dm_with(user_id, json!({ "attachments": [video] }))
            .await;

        assert_eq!(bot.texts_sent_to(user_id), [FILE_TOO_LARGE]);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_file_reaches_the_ticket_with_its_message() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        let mut photo = file_of(1024);
        let discord_files = serve(Router::new().fallback(|| async { "a photo" })).await;
        photo["url"] = json!(format!("{discord_files}/photo.png"));

        bot.receive_dm_with(
            user_id,
            json!({ "content": "look", "attachments": [photo] }),
        )
        .await;

        assert_eq!(bot.texts_in(ticket), ["look"]);
        let delivered = &bot.discord.written_messages_in(ticket)[0];
        assert_eq!(delivered["sent_files"], json!(["photo.png"]));
        assert!(bot.texts_sent_to(user_id).is_empty());
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_told_that_their_message_was_lost_when_its_file_could_not_be_fetched() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        let mut photo = file_of(1024);
        let gone = serve(Router::new()).await;
        photo["url"] = json!(format!("{gone}/photo.png"));

        bot.receive_dm_with(
            user_id,
            json!({ "content": "look", "attachments": [photo] }),
        )
        .await;

        assert!(bot.discord.written_messages_in(ticket).is_empty());
        assert_eq!(bot.texts_sent_to(user_id), [NOT_DELIVERED]);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_outside_the_server_is_refused_before_a_category_is_asked_for() {
        let bot = Bot::start().await;
        bot.offer_category("Billing").await;
        let stranger = unique_id();

        bot.receive_dm(stranger, "hello").await;

        assert_eq!(
            bot.texts_sent_to(stranger),
            [
                "**🚫 Your message did not reach the team.**\nOnly members of the server can open a ticket."
            ]
        );
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_told_that_a_message_without_text_or_file_was_not_sent() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        let sticker = json!({ "id": unique_id().to_string(), "name": "wave", "format_type": 1 });

        bot.receive_dm_with(user_id, json!({ "sticker_items": [sticker] }))
            .await;

        assert!(bot.discord.written_messages_in(ticket).is_empty());
        assert_eq!(
            bot.texts_sent_to(user_id),
            [
                "**🚫 Your message was not sent: it has no text and no file.**\nWrite some text instead. Stickers, polls and forwarded messages are not passed on."
            ]
        );
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn pinning_a_message_opens_no_ticket_and_gets_no_answer() {
        const PINNED_A_MESSAGE: u8 = 6;
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);

        bot.receive_dm_with(user_id, json!({ "type": PINNED_A_MESSAGE }))
            .await;

        assert!(bot.discord.channels_in(bot.inbox).is_empty());
        assert!(bot.texts_sent_to(user_id).is_empty());
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_delivered_message_reaches_the_ticket_and_the_user_is_told_nothing() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;

        bot.receive_dm(user_id, "hello").await;

        assert_eq!(bot.texts_in(ticket), ["hello"]);
        assert!(bot.texts_sent_to(user_id).is_empty());
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_first_message_opens_a_ticket_and_the_user_only_gets_the_welcome_message() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);

        bot.receive_dm(user_id, "hello").await;

        let tickets = bot.discord.channels_in(bot.inbox);
        assert_eq!(tickets.len(), 1);
        assert_eq!(bot.texts_in(tickets[0]).last().unwrap(), "hello");
        assert_eq!(bot.texts_sent_to(user_id), [WELCOME]);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_told_once_that_their_ticket_could_not_be_opened() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        bot.discord.delete_channel(bot.inbox);

        bot.receive_dm(user_id, "hello").await;

        assert_eq!(bot.texts_sent_to(user_id), [NOT_DELIVERED]);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_told_once_that_their_first_message_did_not_reach_the_opened_ticket() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        bot.discord.make_new_channels_read_only();

        bot.receive_dm(user_id, "hello").await;

        assert_eq!(bot.discord.channels_in(bot.inbox).len(), 1);
        assert_eq!(bot.texts_sent_to(user_id), [WELCOME, NOT_DELIVERED]);
        bot.db.cleanup().await;
    }
}
