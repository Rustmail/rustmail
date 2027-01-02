use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::errors::*;
use serenity::all::{Message, MessageId, UserId};
use serenity::client::Context;
use sqlx::{Error, SqlitePool};

#[derive(Debug, Clone)]
pub struct MessageIds {
    pub dm_message_id: Option<String>,
    pub inbox_message_id: Option<String>,
}

#[allow(
    clippy::too_many_arguments,
    reason = "each argument feeds the inserted row"
)]
pub async fn insert_staff_message(
    ctx: &Context,
    inbox_msg: &Message,
    dm_msg_id: Option<String>,
    thread_id: &str,
    staff_user_id: UserId,
    is_anonymous: bool,
    pool: &SqlitePool,
    config: &Config,
    message_number: Option<i64>,
) -> Result<(), Error> {
    let inbox_message_id = inbox_msg.id.to_string();
    let user_id = staff_user_id.get() as i64;

    let user_name = staff_user_id
        .to_user(ctx)
        .await
        .map(|user| user.name)
        .unwrap_or_else(|_| "Unknown".to_string());

    let content = extract_message_content(inbox_msg, config);

    sqlx::query!(
        r#"
        INSERT INTO thread_messages (
            thread_id, user_id, user_name, is_anonymous, dm_message_id, inbox_message_id, message_number, content, thread_status
        ) VALUES (
            ?, ?, ?, ?, ?, ?, ?, ?, ?
        )
        "#,
        thread_id,
        user_id,
        user_name,
        is_anonymous,
        dm_msg_id,
        inbox_message_id,
        message_number,
        content,
        1
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_message_ids_by_number(
    message_number: i64,
    thread_id: &str,
    pool: &SqlitePool,
) -> ModmailResult<Option<MessageIds>> {
    let row = sqlx::query!(
        "SELECT dm_message_id, inbox_message_id FROM thread_messages WHERE message_number = ? AND thread_id = ?",
        message_number,
        thread_id
    )
    .fetch_optional(pool)
    .await
    .map_err(failed_to("find a staff reply by its number"))?;

    Ok(row.map(|row| MessageIds {
        dm_message_id: row.dm_message_id,
        inbox_message_id: row.inbox_message_id,
    }))
}

pub async fn update_message_content(
    message_id: &str,
    new_content: &str,
    pool: &SqlitePool,
) -> ModmailResult<()> {
    sqlx::query!(
        "UPDATE thread_messages SET content = ? WHERE dm_message_id = ? OR inbox_message_id = ?",
        new_content,
        message_id,
        message_id
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn delete_message(message_id: &str, pool: &SqlitePool) -> Result<(), Error> {
    sqlx::query!(
        "DELETE FROM thread_messages WHERE dm_message_id = ? OR inbox_message_id = ?",
        message_id,
        message_id
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn update_message_numbers_after_deletion(
    channel_id: &str,
    deleted_number: i64,
    pool: &SqlitePool,
) -> Result<(), Error> {
    let thread_id = match sqlx::query_scalar!(
        "SELECT id FROM threads WHERE channel_id = ? AND status = 1",
        channel_id
    )
    .fetch_optional(pool)
    .await?
    {
        Some(id) => id,
        None => return Ok(()),
    };

    sqlx::query!(
        "UPDATE thread_messages SET message_number = message_number - 1
         WHERE thread_id = ? AND message_number > ? AND message_number IS NOT NULL",
        thread_id,
        deleted_number
    )
    .execute(pool)
    .await?;

    Ok(())
}

fn extract_message_content(msg: &Message, config: &Config) -> String {
    let mut content = if config.thread.embedded_message {
        msg.embeds
            .first()
            .and_then(|e| e.description.clone())
            .unwrap_or_else(|| msg.content.clone())
    } else {
        msg.content.clone()
    };

    if !content.is_empty() && config.thread.block_quote {
        content = content.replace(">>> ", "");
    }

    content
}

pub async fn recovery_start(ticket_id: &str, pool: &SqlitePool) -> ModmailResult<MessageId> {
    let known = sqlx::query!(
        r#"
        SELECT unixepoch(t.created_at) as "ticket_opened_at!: i64",
               (SELECT MAX(CAST(m.dm_message_id AS INTEGER))
                FROM thread_messages m
                WHERE m.thread_id = t.id) as "last_dm_id: i64"
        FROM threads t
        WHERE t.id = ?
        "#,
        ticket_id
    )
    .fetch_one(pool)
    .await
    .map_err(failed_to("find the last direct message of a ticket"))?;

    Ok(match known.last_dm_id {
        Some(id) => MessageId::new(id as u64),
        None => first_message_id_at(known.ticket_opened_at),
    })
}

pub async fn recorded_direct_messages(
    ticket_id: &str,
    pool: &SqlitePool,
) -> ModmailResult<Vec<MessageId>> {
    let recorded = sqlx::query_scalar!(
        r#"
        SELECT CAST(dm_message_id AS INTEGER) as "id!: i64"
        FROM thread_messages
        WHERE thread_id = ? AND dm_message_id IS NOT NULL
        "#,
        ticket_id
    )
    .fetch_all(pool)
    .await
    .map_err(failed_to("list the direct messages of a ticket"))?;

    Ok(recorded
        .into_iter()
        .map(|id| MessageId::new(id as u64))
        .collect())
}

fn first_message_id_at(unix_seconds: i64) -> MessageId {
    const DISCORD_EPOCH_SECONDS: i64 = 1_420_070_400;
    const TIMESTAMP_SHIFT: u32 = 22;
    let milliseconds = (unix_seconds - DISCORD_EPOCH_SECONDS).max(1) as u64 * 1000;
    MessageId::new(milliseconds << TIMESTAMP_SHIFT)
}

pub async fn get_message_ids_by_message_id(
    message_id: &str,
    pool: &SqlitePool,
) -> Option<MessageIds> {
    let result = sqlx::query!(
        "SELECT dm_message_id, inbox_message_id FROM thread_messages WHERE dm_message_id = ? OR inbox_message_id = ?",
        message_id,
        message_id
    )
    .fetch_optional(pool)
    .await;

    match result {
        Ok(Some(row)) => Some(MessageIds {
            dm_message_id: row.dm_message_id,
            inbox_message_id: row.inbox_message_id,
        }),
        Ok(None) => None,
        Err(e) => {
            eprintln!("Database error getting message IDs by message ID: {:?}", e);
            None
        }
    }
}

pub async fn insert_user_message_with_ids(
    dm_msg: &Message,
    thread_msg: &Message,
    thread_id: &str,
    is_anonymous: bool,
    pool: &SqlitePool,
    config: &Config,
) -> Result<(), Error> {
    let user_id = dm_msg.author.id.get() as i64;
    let dm_message_id = dm_msg.id.to_string();
    let inbox_message_id = thread_msg.id.to_string();

    let user_name = get_user_name_from_thread_id(thread_id, pool)
        .await
        .unwrap_or_else(|| dm_msg.author.name.clone());

    let content = extract_message_content(dm_msg, config);

    sqlx::query!(
        r#"
        INSERT INTO thread_messages (
            thread_id, user_id, user_name, is_anonymous, dm_message_id, inbox_message_id, content, thread_status
        ) VALUES (
            ?, ?, ?, ?, ?, ?, ?, ?
        )
        "#,
        thread_id,
        user_id,
        user_name,
        is_anonymous,
        dm_message_id,
        inbox_message_id,
        content,
        1
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn insert_internal_message(
    ctx: &Context,
    msg: &Message,
    thread_id: &str,
    pool: &SqlitePool,
    config: &Config,
) -> Result<(), Error> {
    let user_id = msg.author.id.get() as i64;
    let inbox_message_id = msg.id.to_string();

    let user_name = msg
        .author
        .id
        .to_user(ctx)
        .await
        .map(|user| user.name)
        .unwrap_or_else(|_| "Unknown".to_string());

    let content = extract_message_content(msg, config);

    sqlx::query!(
        r#"
        INSERT INTO thread_messages (
            thread_id, user_id, user_name, is_anonymous, inbox_message_id, content, thread_status, is_internal
        ) VALUES (
            ?, ?, ?, ?, ?, ?, ?, ?
        )
        "#,
        thread_id,
        user_id,
        user_name,
        false,
        inbox_message_id,
        content,
        1,
        true
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_thread_message_by_inbox_message_id(
    inbox_message_id: &str,
    pool: &SqlitePool,
) -> ModmailResult<ThreadMessage> {
    let row = sqlx::query!(
        r#"
        SELECT id, thread_id, user_id, user_name, is_anonymous,
               inbox_message_id, message_number,
               created_at as "created_at: String", content, is_internal
        FROM thread_messages
        WHERE inbox_message_id = ?
        ORDER BY created_at DESC
        LIMIT 1
        "#,
        inbox_message_id
    )
    .fetch_optional(pool)
    .await?;

    let latest: ThreadMessage = match row.map(|row| ThreadMessage {
        _id: row.id,
        thread_id: row.thread_id,
        user_id: row.user_id,
        user_name: row.user_name,
        is_anonymous: row.is_anonymous,
        inbox_message_id: row.inbox_message_id,
        message_number: row.message_number,
        _created_at: row.created_at,
        content: row.content,
        _is_internal: row.is_internal,
    }) {
        Some(row) => row,
        None => {
            return Err(message_not_found(
                "Unable to retrieve thread_message from inbox_message_id",
            ));
        }
    };

    Ok(latest)
}

pub async fn get_thread_message_by_message_id(
    message_id: &str,
    pool: &SqlitePool,
) -> ModmailResult<ThreadMessage> {
    let row = sqlx::query!(
        r#"
        SELECT id, thread_id, user_id, user_name, is_anonymous,
               inbox_message_id, message_number,
               created_at as "created_at: String", content, is_internal
        FROM thread_messages
        WHERE dm_message_id = ? OR inbox_message_id = ?
        ORDER BY created_at DESC
        LIMIT 1
        "#,
        message_id,
        message_id
    )
    .fetch_optional(pool)
    .await?;

    let message: ThreadMessage = match row.map(|row| ThreadMessage {
        _id: row.id,
        thread_id: row.thread_id,
        user_id: row.user_id,
        user_name: row.user_name,
        is_anonymous: row.is_anonymous,
        inbox_message_id: row.inbox_message_id,
        message_number: row.message_number,
        _created_at: row.created_at,
        content: row.content,
        _is_internal: row.is_internal,
    }) {
        Some(row) => row,
        None => {
            return Err(message_not_found(
                "Unable to retrieve thread_message from message_id",
            ));
        }
    };

    Ok(message)
}

pub async fn get_thread_message_by_dm_message_id(
    dm_message_id: MessageId,
    pool: &SqlitePool,
) -> ModmailResult<ThreadMessage> {
    let dm_message_id_str = dm_message_id.to_string();

    let row = sqlx::query!(
        r#"
        SELECT id, thread_id, user_id, user_name, is_anonymous,
               inbox_message_id, message_number,
               created_at as "created_at: String", content, is_internal
        FROM thread_messages
        WHERE dm_message_id = ?
        AND thread_status = 1
        ORDER BY created_at DESC
        LIMIT 1
        "#,
        dm_message_id_str
    )
    .fetch_optional(pool)
    .await?;

    let message: ThreadMessage = match row.map(|row| ThreadMessage {
        _id: row.id,
        thread_id: row.thread_id,
        user_id: row.user_id,
        user_name: row.user_name,
        is_anonymous: row.is_anonymous,
        inbox_message_id: row.inbox_message_id,
        message_number: row.message_number,
        _created_at: row.created_at,
        content: row.content,
        _is_internal: row.is_internal,
    }) {
        Some(row) => row,
        None => {
            return Err(message_not_found(
                "Unable to retrieve thread_message from dm_message_id",
            ));
        }
    };

    Ok(message)
}

#[derive(Debug, Clone)]
pub struct ThreadMessage {
    pub _id: i64,
    pub thread_id: String,
    pub user_id: i64,
    pub user_name: String,
    pub is_anonymous: bool,
    pub inbox_message_id: Option<String>,
    pub message_number: Option<i64>,
    pub _created_at: String,
    pub content: String,
    pub _is_internal: bool,
}
