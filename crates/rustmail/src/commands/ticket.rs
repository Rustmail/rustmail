use crate::prelude::commands::*;
use crate::prelude::db::*;
use crate::prelude::errors::*;
use crate::prelude::modules::*;
use crate::prelude::types::*;
use crate::prelude::utils::*;
use sqlx::SqlitePool;

pub async fn current_ticket(invocation: &Invocation, pool: &SqlitePool) -> ModmailResult<Thread> {
    fetch_thread(pool, &invocation.channel_id().to_string()).await
}

pub async fn ticket_status(ticket: &Thread, pool: &SqlitePool) -> ModmailResult<TicketState> {
    get_thread_status(&ticket.id, pool)
        .await?
        .ok_or_else(|| missing_ticket_status(&ticket.id))
}

pub enum ChannelRename {
    Applied,
    Delayed,
}

pub async fn save_ticket_status(
    invocation: &Invocation,
    ticket: &Thread,
    status: &TicketState,
    pool: &SqlitePool,
) -> ModmailResult<ChannelRename> {
    update_thread_status_db(&ticket.id, status, pool).await?;
    let applied = update_thread_status_ui(invocation.ctx(), status)
        .await
        .unwrap_or(true);
    Ok(if applied {
        ChannelRename::Applied
    } else {
        ChannelRename::Delayed
    })
}
