use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::notices::*;
use crate::prelude::utils::*;
use serenity::all::{
    ActionRowComponent, ChannelId, ComponentInteraction, Context, CreateChannel, GuildChannel,
    GuildId, Message, ModalInteraction, UserId,
};
use serenity::builder::{CreateInteractionResponse, EditMessage};
use std::collections::HashMap;
use std::str::FromStr;
use std::time::Duration;
use tokio::time::sleep;

pub async fn create_or_get_thread_for_user(
    ctx: &Context,
    config: &Config,
    user_id: UserId,
    discord_category_override: Option<u64>,
    ticket_category_id: Option<&str>,
) -> ModmailResult<(ChannelId, bool)> {
    let pool = config
        .db_pool
        .as_ref()
        .ok_or_else(database_connection_failed)?;

    let username = match user_id.to_user(ctx).await {
        Ok(u) => u.name.clone(),
        Err(_) => user_id.get().to_string(),
    };

    let thread_name = format!("🔴・{}・0m", username);

    let staff_guild_id = GuildId::new(config.bot.get_staff_guild_id());
    let parent_id = discord_category_override.unwrap_or(config.thread.inbox_category_id);
    let channel_builder = CreateChannel::new(&thread_name).category(ChannelId::new(parent_id));

    let channel = staff_guild_id
        .create_channel(&ctx.http, channel_builder)
        .await?;

    let thread_id = match create_thread_for_user(
        &channel,
        user_id.get() as i64,
        &username,
        false,
        pool,
    )
    .await
    {
        Ok(id) => id,
        Err(e) => {
            eprintln!("Error creating thread: {}", e);
            // Don't leave an orphan channel behind in the inbox category.
            let _ = channel.delete(&ctx.http).await;
            return Err(e.into());
        }
    };

    if let Some(cat_id) = ticket_category_id
        && let Err(e) = set_thread_category(&thread_id, Some(cat_id), pool).await
    {
        eprintln!("Failed to set thread category for thread {thread_id}: {e}");
    }

    let canonical_channel_id_str =
        found_or_logged(get_thread_channel_by_user_id(user_id, pool).await);
    let (target_channel_id, is_new_thread) =
        if let Some(canonical_id_str) = canonical_channel_id_str {
            let canonical_matches = canonical_id_str == channel.id.to_string();
            if !canonical_matches {
                let _ = channel.delete(&ctx.http).await;
                (
                    ChannelId::new(canonical_id_str.parse::<u64>().unwrap_or(channel.id.get())),
                    false,
                )
            } else {
                (channel.id, true)
            }
        } else {
            (channel.id, true)
        };

    if is_new_thread {
        post_ticket_recap(ctx, config, target_channel_id, user_id, &username).await;

        let _ = MessageBuilder::system_message(ctx, config)
            .content(&config.bot.welcome_message)
            .to_user(user_id)
            .send(true)
            .await;

        println!("Thread created successfully");
    }

    Ok((target_channel_id, is_new_thread))
}

pub async fn create_channel(ctx: &Context, msg: &Message, config: &Config) -> ModmailResult<()> {
    if !is_community_member(ctx, config, msg.author.id).await? {
        refuse_user_outside_community(ctx, config, msg).await;
        return Ok(());
    }

    const MAX_ATTACHMENT_SIZE: u32 = 8 * 1024 * 1024;
    for attachment in &msg.attachments {
        if attachment.size > MAX_ATTACHMENT_SIZE {
            let _ = MessageBuilder::system_message(ctx, config)
                .translated_content(
                    "discord.attachment_too_large",
                    None,
                    Some(msg.author.id),
                    None,
                )
                .await
                .to_user(msg.author.id)
                .send(true)
                .await;

            return Ok(());
        }
    }

    let (target_channel_id, _is_new_thread) =
        create_or_get_thread_for_user(ctx, config, msg.author.id, None, None).await?;

    send_to_thread(ctx, target_channel_id, msg, config, false).await?;
    Ok(())
}

fn parse_thread_interaction(custom_id: &str) -> Option<String> {
    let parts: Vec<&str> = custom_id.split(':').collect();
    if parts.len() >= 2 && (parts[0] == "ticket" || parts[0] == "thread") {
        Some(parts[1].to_string())
    } else {
        None
    }
}

async fn refuse_user_outside_community(ctx: &Context, config: &Config, msg: &Message) {
    let refusal = Notice::Refusal {
        headline: Text::MessageDidNotReachTheTeam,
        details: vec![Text::OnlyMembersCanOpenATicket],
    };
    reply_to(&ctx.http, config, msg, &refusal).await;
}

pub async fn handle_thread_modal_interaction(
    ctx: &Context,
    config: &Config,
    interaction: &mut ModalInteraction,
) -> ModmailResult<()> {
    let Some(action) = parse_thread_interaction(&interaction.data.custom_id) else {
        return Ok(());
    };
    interaction
        .create_response(&ctx.http, CreateInteractionResponse::Acknowledge)
        .await?;

    let lock = get_thread_lock(config, interaction.channel_id.get());
    let _guard = lock
        .try_lock()
        .map_err(|_| ModmailError::Thread(ThreadError::ActionInProgress))?;

    match action.as_str() {
        "create" => open_ticket_in_channel(ctx, config, interaction).await,
        _ => Err(ModmailError::Generic(format!(
            "Unknown ticket form: {action}"
        ))),
    }
}

async fn open_ticket_in_channel(
    ctx: &Context,
    config: &Config,
    interaction: &ModalInteraction,
) -> ModmailResult<()> {
    let pool = config
        .db_pool
        .as_ref()
        .ok_or_else(database_connection_failed)?;

    let typed = typed_user_id(interaction).unwrap_or_default();
    let user_id = UserId::from_str(&typed)
        .map_err(|_| ModmailError::Discord(DiscordError::InvalidUserId(typed)))?;
    let user = user_without_ticket(ctx, user_id, pool).await?;
    let channel = inbox_channel(ctx, config, interaction.channel_id).await?;

    create_thread_for_user(&channel, user_id.get() as i64, &user.name, false, pool).await?;

    let mut params = HashMap::new();
    params.insert("user".to_string(), user.name.clone());

    let _ = MessageBuilder::system_message(ctx, config)
        .translated_content(
            "new_thread.welcome_message",
            Some(&params),
            None,
            Some(channel.guild_id.get()),
        )
        .await
        .to_channel(interaction.channel_id)
        .send(true)
        .await;

    let _ = MessageBuilder::system_message(ctx, config)
        .translated_content("new_thread.dm_notification", None, Some(user_id), None)
        .await
        .to_user(user_id)
        .send(true)
        .await;

    let mut params = HashMap::new();
    params.insert(
        "channel".to_string(),
        format!("<#{}>", interaction.channel_id),
    );
    let _ = interaction
        .create_followup(
            &ctx.http,
            MessageBuilder::system_message(ctx, config)
                .translated_content("thread.created", Some(&params), None, None)
                .await
                .to_channel(interaction.channel_id)
                .build_interaction_message_followup()
                .await
                .ephemeral(true),
        )
        .await;

    match &interaction.message {
        Some(message) => {
            let _ = message.delete(&ctx.http).await;
        }
        None => {
            eprintln!("Failed to delete interaction message!");
        }
    }
    Ok(())
}

fn typed_user_id(interaction: &ModalInteraction) -> Option<String> {
    interaction
        .data
        .components
        .iter()
        .flat_map(|row| row.components.iter())
        .find_map(|component| match component {
            ActionRowComponent::InputText(input) if input.custom_id == "thread:create:user_id" => {
                input.value.as_deref().map(|typed| typed.trim().to_string())
            }
            _ => None,
        })
}

async fn inbox_channel(
    ctx: &Context,
    config: &Config,
    channel_id: ChannelId,
) -> ModmailResult<GuildChannel> {
    let inbox_category = ChannelId::new(config.thread.inbox_category_id);
    channel_id
        .to_channel(&ctx.http)
        .await?
        .guild()
        .filter(|channel| channel.parent_id == Some(inbox_category))
        .ok_or(ModmailError::Thread(ThreadError::NotInTheInboxCategory))
}

pub async fn handle_thread_component_interaction(
    ctx: &Context,
    config: &Config,
    interaction: &mut ComponentInteraction,
) -> ModmailResult<()> {
    let Some(action) = parse_thread_interaction(&interaction.data.custom_id) else {
        return Ok(());
    };

    let lock = get_thread_lock(config, interaction.channel_id.get());
    let _guard = lock
        .try_lock()
        .map_err(|_| ModmailError::Thread(ThreadError::ActionInProgress))?;

    if action == "wants_to_create" {
        return ask_for_the_user(ctx, config, interaction).await;
    }
    interaction
        .create_response(&ctx.http, CreateInteractionResponse::Acknowledge)
        .await?;

    match action.as_str() {
        "delete" => {
            let mut params = HashMap::new();
            params.insert(
                "seconds".to_string(),
                format!("{}", config.thread.time_to_close_thread),
            );
            params.insert("user".to_string(), format!("<@{}>", interaction.user.id));

            let _ = interaction
                .create_followup(
                    &ctx.http,
                    MessageBuilder::system_message(ctx, config)
                        .translated_content("thread.thread_closing", Some(&params), None, None)
                        .await
                        .to_channel(interaction.channel_id)
                        .build_interaction_message_followup()
                        .await,
                )
                .await;

            sleep(Duration::from_secs(config.thread.time_to_close_thread)).await;

            interaction.channel_id.delete(&ctx.http).await?;
        }
        "keep" => {
            let _ = interaction
                .create_followup(
                    &ctx.http,
                    MessageBuilder::system_message(ctx, config)
                        .translated_content("thread.will_remain_open", None, None, None)
                        .await
                        .to_channel(interaction.channel_id)
                        .build_interaction_message_followup()
                        .await,
                )
                .await;

            let builder = EditMessage::default().components(vec![]);

            interaction.message.edit(&ctx.http, builder).await?;
        }
        "dont_create" => {
            interaction.message.delete(&ctx.http).await?;
        }
        _ => {
            return Err(ModmailError::Generic(format!(
                "Unknown ticket button: {action}"
            )));
        }
    }
    Ok(())
}

async fn ask_for_the_user(
    ctx: &Context,
    config: &Config,
    interaction: &ComponentInteraction,
) -> ModmailResult<()> {
    let modal = modal(
        "thread:create",
        get_translated_message(
            config,
            "thread.modal_to_create_ticket",
            None,
            None,
            None,
            None,
        )
        .await,
    )
    .short_input(
        "thread:create:user_id",
        "User ID",
        Some("1234567890123456789"),
        true,
    )
    .build();

    interaction
        .create_response(&ctx.http, CreateInteractionResponse::Modal(modal))
        .await?;
    Ok(())
}
