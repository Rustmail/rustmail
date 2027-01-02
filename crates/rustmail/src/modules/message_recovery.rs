use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::notices::*;
use crate::prelude::utils::*;
use chrono::{DateTime, Utc};
use serenity::all::{Context, GetMessages, Message, MessageId, UserId};
use sqlx::SqlitePool;
use std::collections::{HashMap, HashSet};

pub struct MessageRecoveryResult {
    pub thread_id: String,
    pub recovered_count: u32,
    pub success: bool,
    pub error_message: Option<String>,
}

pub async fn recover_missing_messages(
    ctx: &Context,
    config: &Config,
) -> Vec<MessageRecoveryResult> {
    let pool = match &config.db_pool {
        Some(pool) => pool,
        None => {
            eprintln!("Database pool is not set in config.");
            return vec![];
        }
    };

    let last_recovery = match get_last_recovery_timestamp(pool).await {
        Ok(Some(timestamp)) => match DateTime::parse_from_rfc3339(&timestamp) {
            Ok(dt) => dt.with_timezone(&Utc),
            Err(_) => Utc::now() - chrono::Duration::hours(1),
        },
        Ok(None) => Utc::now() - chrono::Duration::hours(1),
        Err(e) => {
            eprintln!("Failed to get last recovery timestamp: {}", e);
            Utc::now() - chrono::Duration::hours(1)
        }
    };

    let started_at = Utc::now();
    let mut open_tickets = Vec::new();
    for ticket in get_all_opened_threads(pool).await {
        let start = recovery_start(&ticket.id, pool).await;
        open_tickets.push((ticket, start));
    }

    let waiting_users_are_done = queue_messages_missed_while_choosing(ctx, config, pool).await;

    let mut results = Vec::new();
    for (ticket, start) in open_tickets {
        let recovered = match start {
            Ok(start) => {
                deliver_missed_messages(ctx, config, pool, &ticket, start, last_recovery).await
            }
            Err(error) => Err(error),
        };
        results.push(MessageRecoveryResult {
            thread_id: ticket.id,
            success: recovered.is_ok(),
            recovered_count: *recovered.as_ref().unwrap_or(&0),
            error_message: recovered.err().map(|error| error.to_string()),
        });
    }

    let nothing_left = waiting_users_are_done && results.iter().all(|result| result.success);
    let recovered_until = if nothing_left {
        started_at
    } else {
        last_recovery
    };
    if let Err(e) = set_last_recovery_timestamp(recovered_until, pool).await {
        eprintln!("Failed to update last recovery timestamp: {}", e);
    }

    results
}

async fn queue_messages_missed_while_choosing(
    ctx: &Context,
    config: &Config,
    pool: &SqlitePool,
) -> bool {
    let Some(waiting) = ok_or_logged(list_all_pending_selections(pool).await) else {
        return false;
    };
    let mut all_done = true;
    for selection in waiting {
        let queued = queue_missed_messages(ctx, config, pool, selection.user_id).await;
        all_done &= ok_or_logged(queued).is_some();
    }
    all_done
}

async fn queue_missed_messages(
    ctx: &Context,
    config: &Config,
    pool: &SqlitePool,
    user_id: i64,
) -> ModmailResult<()> {
    let user_mutex = get_thread_lock(config, user_id as u64);
    let _guard = user_mutex.lock().await;

    let Some(selection) = get_pending_selection(user_id, pool).await? else {
        return Ok(());
    };
    let queued = selection.waiting_messages();
    let Some(first) = queued.first() else {
        return Ok(());
    };

    let user = UserId::new(user_id as u64);
    let messages = direct_messages_after(ctx, user, *first).await?;
    for message in missed_messages(messages, &queued) {
        match refuse_what_cannot_be_forwarded(&message) {
            Ok(()) => append_queued_message(user_id, &message.id.to_string(), pool).await?,
            Err(refused) => {
                reply_to(&ctx.http, config, &message, &refused.notice()).await;
            }
        }
    }
    Ok(())
}

async fn deliver_missed_messages(
    ctx: &Context,
    config: &Config,
    pool: &SqlitePool,
    ticket: &Thread,
    start: MessageId,
    last_recovery: DateTime<Utc>,
) -> ModmailResult<u32> {
    let user_mutex = get_thread_lock(config, ticket.user_id as u64);
    let _guard = user_mutex.lock().await;

    let channel_id = ticket_channel_id(&ticket.channel_id)?;
    let user_id = UserId::new(ticket.user_id as u64);
    let messages = direct_messages_after(ctx, user_id, start).await?;
    let delivered = recorded_direct_messages(&ticket.id, pool).await?;

    let mut recovered_count = 0;
    for message in missed_messages(messages, &delivered) {
        if message.timestamp.unix_timestamp() < last_recovery.timestamp() {
            continue;
        }
        match forward_to_ticket(ctx, config, channel_id, &message).await {
            Ok(()) => recovered_count += 1,
            Err(undelivered) => {
                reply_to(&ctx.http, config, &message, &undelivered.notice()).await;
            }
        }
    }

    if recovered_count > 0 {
        let mut params = HashMap::new();
        params.insert("count".to_string(), recovered_count.to_string());

        let _ = MessageBuilder::system_message(ctx, config)
            .translated_content(
                "recovery.messages_recovered",
                Some(&params),
                Some(user_id),
                None,
            )
            .await
            .to_channel(channel_id)
            .send(true)
            .await;
    }

    Ok(recovered_count)
}

async fn direct_messages_after(
    ctx: &Context,
    user_id: UserId,
    start: MessageId,
) -> ModmailResult<Vec<Message>> {
    const MOST_MESSAGES_DISCORD_GIVES: u8 = 100;

    let channel = user_id.create_dm_channel(&ctx.http).await?;
    let mut messages: Vec<Message> = Vec::new();
    loop {
        let last_read = messages.last().map_or(start, |message| message.id);
        let wanted = GetMessages::new()
            .after(last_read)
            .limit(MOST_MESSAGES_DISCORD_GIVES);
        let mut page = channel.messages(&ctx.http, wanted).await?;
        page.sort_unstable_by_key(|message| message.id);

        let is_last_page = page.len() < usize::from(MOST_MESSAGES_DISCORD_GIVES);
        messages.extend(page);
        if is_last_page {
            return Ok(messages);
        }
    }
}

fn missed_messages(messages: Vec<Message>, received: &[MessageId]) -> Vec<Message> {
    let answered_by_the_bot: HashSet<MessageId> = messages
        .iter()
        .filter(|message| message.author.bot)
        .filter_map(|answer| answer.message_reference.as_ref()?.message_id)
        .collect();

    messages
        .into_iter()
        .filter(|message| {
            is_written_by_a_user(message)
                && !received.contains(&message.id)
                && !answered_by_the_bot.contains(&message.id)
        })
        .collect()
}

pub async fn send_recovery_summary(
    _ctx: &Context,
    config: &Config,
    results: &[MessageRecoveryResult],
) {
    let total_recovered: u32 = results.iter().map(|r| r.recovered_count).sum();
    let successful_threads = results.iter().filter(|r| r.success).count();
    let failed_threads = results.len() - successful_threads;

    if total_recovered == 0 && failed_threads == 0 {
        return;
    }

    let mut params = HashMap::new();
    params.insert("total".to_string(), total_recovered.to_string());
    params.insert("threads".to_string(), successful_threads.to_string());
    params.insert("failed".to_string(), failed_threads.to_string());

    let summary_message =
        get_translated_message(config, "recovery.summary", Some(&params), None, None, None).await;

    println!("=== Récupération des messages terminée ===");
    println!("{}", summary_message);

    for result in results {
        if result.recovered_count > 0 {
            println!(
                "Thread {}: {} messages récupérés",
                result.thread_id, result.recovered_count
            );
        }
        if let Some(error) = &result.error_message {
            println!("Thread {}: Erreur - {}", result.thread_id, error);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::*;
    use axum::Router;
    use serde_json::{Value, json};
    use serenity::all::ChannelId;
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::sync::Semaphore;
    use tokio::time::sleep;

    async fn recover(bot: &Bot) {
        let channel = bot.discord.add_ticket_channel(Some(bot.inbox));
        bot.receive_text_command(channel, "!recover").await;
    }

    struct SlowSite {
        url: String,
        visited: Arc<Semaphore>,
        answers: Arc<Semaphore>,
    }

    impl SlowSite {
        async fn start() -> Self {
            let visited = Arc::new(Semaphore::new(0));
            let answers = Arc::new(Semaphore::new(0));
            let (visits, allowed) = (visited.clone(), answers.clone());
            let url = serve(Router::new().fallback(move || async move {
                visits.add_permits(1);
                let _allowed = allowed.acquire().await;
                "a photo"
            }))
            .await;
            Self {
                url,
                visited,
                answers,
            }
        }

        fn photo(&self) -> Value {
            file("photo.png", 7, &format!("{}/photo.png", self.url))
        }

        async fn visited(&self) {
            let _ = self.visited.acquire().await;
        }

        fn answer(&self) {
            self.answers.add_permits(1);
        }
    }

    fn times_written(bot: &Bot, ticket: ChannelId, text: &str) -> usize {
        bot.texts_in(ticket).iter().filter(|t| *t == text).count()
    }

    #[tokio::test]
    async fn a_message_missed_after_an_internal_message_is_recovered() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        bot.receive_dm(user_id, "hello").await;
        bot.receive_text_command(ticket, "who takes this one?")
            .await;
        bot.discord
            .write_dm_from(user_id, json!({ "content": "anyone there?" }));

        recover(&bot).await;

        assert_eq!(times_written(&bot, ticket, "hello"), 1);
        assert_eq!(times_written(&bot, ticket, "anyone there?"), 1);
        assert!(bot.texts_sent_to(user_id).is_empty());
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn the_first_message_of_a_ticket_opened_by_the_team_is_recovered() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        bot.discord
            .write_dm_from(user_id, json!({ "content": "hello" }));

        recover(&bot).await;

        assert_eq!(times_written(&bot, ticket, "hello"), 1);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_missed_file_is_recovered() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        let discord_files = serve(Router::new().fallback(|| async { "a photo" })).await;
        let photo = file("photo.png", 7, &format!("{discord_files}/photo.png"));
        bot.discord
            .write_dm_from(user_id, json!({ "attachments": [photo] }));

        recover(&bot).await;

        let delivered = &bot.discord.written_messages_in(ticket)[0];
        assert_eq!(delivered["sent_files"], json!(["photo.png"]));
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn every_missed_message_that_could_not_be_recovered_is_answered_once() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        let lost = ["hello", "anyone there?"].map(|text| {
            let dm = bot
                .discord
                .write_dm_from(user_id, json!({ "content": text }));
            dm["id"].clone()
        });
        bot.discord.delete_channel(ticket);

        recover(&bot).await;

        let answers = bot.messages_sent_to(user_id);
        let answered: Vec<_> = answers
            .iter()
            .map(|answer| answer["message_reference"]["message_id"].clone())
            .collect();
        assert_eq!(answered, lost);
        recover(&bot).await;
        assert_eq!(bot.texts_sent_to(user_id), [NOT_DELIVERED, NOT_DELIVERED]);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_told_that_a_missed_message_was_refused() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        bot.open_ticket_with(user_id).await;
        bot.discord
            .write_dm_from(user_id, json!({ "attachments": [large_file()] }));

        recover(&bot).await;

        assert_eq!(bot.texts_sent_to(user_id), [FILE_TOO_LARGE]);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_user_is_not_told_again_about_a_message_that_was_already_refused() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        bot.open_ticket_with(user_id).await;
        bot.receive_dm_with(user_id, json!({ "attachments": [large_file()] }))
            .await;

        recover(&bot).await;

        assert_eq!(bot.texts_sent_to(user_id), [FILE_TOO_LARGE]);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn more_missed_messages_than_discord_gives_at_once_are_recovered() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        let missed: Vec<String> = (1..=101).map(|n| format!("message {n}")).collect();
        for text in &missed {
            bot.discord
                .write_dm_from(user_id, json!({ "content": text }));
        }

        recover(&bot).await;

        assert_eq!(bot.texts_in(ticket)[..101], missed);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_message_missed_while_choosing_a_category_reaches_the_ticket() {
        let bot = Bot::start().await;
        let billing = bot.offer_category("Billing").await;
        let user_id = bot.discord.add_member(&[]);
        bot.receive_dm(user_id, "hello").await;
        bot.discord
            .write_dm_from(user_id, json!({ "content": "anyone there?" }));

        recover(&bot).await;
        bot.receive_click(user_id, "Billing").await;

        let ticket = bot.discord.channels_in(billing)[0];
        assert_eq!(times_written(&bot, ticket, "hello"), 1);
        assert_eq!(times_written(&bot, ticket, "anyone there?"), 1);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_message_missed_while_messages_could_not_be_read_is_recovered_later() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        bot.discord
            .write_dm_from(user_id, json!({ "content": "hello" }));
        sleep(Duration::from_millis(1100)).await;

        bot.discord.make_received_messages_unreadable();
        recover(&bot).await;
        bot.discord.make_received_messages_readable();
        recover(&bot).await;

        assert_eq!(times_written(&bot, ticket, "hello"), 1);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_message_received_during_recovery_hides_no_missed_message() {
        let bot = Bot::start().await;
        let site = SlowSite::start().await;
        let first = bot.discord.add_member(&[]);
        bot.open_ticket_with(first).await;
        let second = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(second).await;
        bot.discord
            .write_dm_from(first, json!({ "attachments": [site.photo()] }));
        bot.discord
            .write_dm_from(second, json!({ "content": "missed" }));

        tokio::join!(recover(&bot), async {
            site.visited().await;
            bot.receive_dm(second, "live").await;
            site.answer();
        });

        assert_eq!(times_written(&bot, ticket, "missed"), 1);
        assert_eq!(times_written(&bot, ticket, "live"), 1);
        bot.db.cleanup().await;
    }

    #[tokio::test]
    async fn a_message_being_delivered_is_not_recovered_a_second_time() {
        let bot = Bot::start().await;
        let site = SlowSite::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        let message = json!({ "content": "look", "attachments": [site.photo()] });

        tokio::join!(bot.receive_dm_with(user_id, message), async {
            site.visited().await;
            tokio::join!(recover(&bot), async {
                sleep(Duration::from_millis(200)).await;
                site.answer();
            });
        });

        assert_eq!(times_written(&bot, ticket, "look"), 1);
        bot.db.cleanup().await;
    }
}
