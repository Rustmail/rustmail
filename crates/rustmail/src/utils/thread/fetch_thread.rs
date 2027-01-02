use crate::prelude::db::*;
use crate::prelude::errors::*;
use serenity::all::ChannelId;
use sqlx::SqlitePool;

pub async fn fetch_thread(db_pool: &SqlitePool, channel_id: &str) -> ModmailResult<Thread> {
    get_thread_by_channel_id(channel_id, db_pool)
        .await?
        .ok_or(ModmailError::Thread(ThreadError::NotAThreadChannel))
}

pub fn ticket_channel_id(stored: &str) -> ModmailResult<ChannelId> {
    stored
        .parse()
        .map_err(failed_to("read the channel of a ticket"))
}
