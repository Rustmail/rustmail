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

    let threads = get_all_opened_threads(pool).await;

    let mut results = Vec::new();

    for thread in threads {
        let result = recover_messages_for_thread(ctx, &thread, pool, config, last_recovery).await;
        results.push(result);
    }

    if let Err(e) = update_last_recovery_timestamp(pool).await {
        eprintln!("Failed to update last recovery timestamp: {}", e);
    }

    results
}

async fn recover_messages_for_thread(
    ctx: &Context,
    thread: &Thread,
    pool: &SqlitePool,
    config: &Config,
    last_recovery: DateTime<Utc>,
) -> MessageRecoveryResult {
    let recovered = deliver_missed_messages(ctx, thread, pool, config, last_recovery).await;
    MessageRecoveryResult {
        thread_id: thread.id.clone(),
        success: recovered.is_ok(),
        recovered_count: *recovered.as_ref().unwrap_or(&0),
        error_message: recovered.err().map(|error| error.to_string()),
    }
}

async fn deliver_missed_messages(
    ctx: &Context,
    thread: &Thread,
    pool: &SqlitePool,
    config: &Config,
    last_recovery: DateTime<Utc>,
) -> ModmailResult<u32> {
    const MOST_MESSAGES_DISCORD_GIVES: u8 = 100;

    let channel_id = ticket_channel_id(&thread.channel_id)?;
    let user_id = UserId::new(thread.user_id as u64);
    let last_known = last_known_direct_message(&thread.id, pool).await?;
    let after_it = GetMessages::new()
        .after(last_known)
        .limit(MOST_MESSAGES_DISCORD_GIVES);
    let mut messages = user_id
        .create_dm_channel(&ctx.http)
        .await?
        .messages(&ctx.http, after_it)
        .await?;
    messages.reverse();

    let already_answered = answered_by_the_bot(&messages);
    let missed = messages.iter().filter(|message| {
        is_written_by_a_user(message)
            && !already_answered.contains(&message.id)
            && message.timestamp.unix_timestamp() >= last_recovery.timestamp()
    });

    let mut recovered_count = 0;
    let mut told_about_a_failure = false;
    for message in missed {
        match forward_to_ticket(ctx, config, channel_id, message).await {
            Ok(()) => recovered_count += 1,
            Err(Undelivered::Failed(error)) if told_about_a_failure => eprintln!("{error}"),
            Err(undelivered) => {
                told_about_a_failure |= matches!(undelivered, Undelivered::Failed(_));
                reply_to(&ctx.http, config, message, &undelivered.notice()).await;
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

fn answered_by_the_bot(messages: &[Message]) -> HashSet<MessageId> {
    messages
        .iter()
        .filter(|message| message.author.bot)
        .filter_map(|answer| answer.message_reference.as_ref()?.message_id)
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

    const FILE_TOO_LARGE: &str = "**🚫 Your message was not sent: a file is over 8 MB.**\nSend a smaller file, or a link to it.";

    async fn recover(bot: &Bot) {
        let channel = bot.discord.add_ticket_channel(Some(bot.inbox));
        bot.receive_text_command(channel, "!recover").await;
    }

    fn large_file() -> Value {
        file(
            "video.mp4",
            8 * 1024 * 1024 + 1,
            "http://127.0.0.1:9/video.mp4",
        )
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
    async fn a_user_is_told_once_however_many_missed_messages_could_not_be_recovered() {
        let bot = Bot::start().await;
        let user_id = bot.discord.add_member(&[]);
        let ticket = bot.open_ticket_with(user_id).await;
        bot.discord
            .write_dm_from(user_id, json!({ "content": "hello" }));
        bot.discord
            .write_dm_from(user_id, json!({ "content": "anyone there?" }));
        bot.discord.delete_channel(ticket);

        recover(&bot).await;

        assert_eq!(bot.texts_sent_to(user_id), [NOT_DELIVERED]);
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
}
