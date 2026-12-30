use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::utils::*;
use chrono::Utc;
use serenity::all::{
    ChannelId, Context, GuildChannel, Http, PermissionOverwriteType, RoleId, UserId,
};
use sqlx::SqlitePool;
use std::sync::LazyLock;
use tokio::time::{Duration, sleep};

/// One closure timer per thread id.
static CLOSURE_TIMERS: LazyLock<KeyedTasks<String>> = LazyLock::new(KeyedTasks::new);

pub fn schedule_one(ctx: &Context, config: &Config, thread_id: String, close_at: i64) {
    let now = Utc::now().timestamp();
    let delay_secs = (close_at - now).max(0) as u64;
    let ctx_clone = ctx.clone();
    let config_clone = config.clone();

    CLOSURE_TIMERS.spawn(thread_id.clone(), async move {
        if delay_secs > 0 {
            sleep(Duration::from_secs(delay_secs)).await;
        }
        let Some(pool) = config_clone.db_pool.as_ref() else {
            return;
        };
        let current = match get_scheduled_closure(&thread_id, pool).await {
            Ok(Some(current)) => current,
            Ok(None) => return,
            Err(e) => {
                eprintln!("Failed to load scheduled closure for thread {thread_id}: {e:?}");
                return;
            }
        };

        if current.close_at > Utc::now().timestamp() {
            schedule_one(
                &ctx_clone,
                &config_clone,
                thread_id.clone(),
                current.close_at,
            );
            return;
        }

        match get_thread_by_id(&thread_id, pool).await {
            Some(thread) => {
                execute_scheduled_closure(&ctx_clone, &config_clone, &thread, &current, pool).await
            }
            None => {
                if let Err(e) = delete_scheduled_closure(&thread_id, pool).await {
                    eprintln!("Failed to delete scheduled closure for thread {thread_id}: {e:?}");
                }
            }
        }
    });
}

async fn execute_scheduled_closure(
    ctx: &Context,
    config: &Config,
    thread: &Thread,
    closure: &ScheduledClosure,
    pool: &SqlitePool,
) {
    let snapshot = closing_snapshot(&ctx.http, &thread.channel_id, closure).await;
    let closed = match close_thread(
        &thread.id,
        &closure.closed_by,
        &snapshot.category_id,
        &snapshot.category_name,
        snapshot.required_permissions,
        pool,
    )
    .await
    {
        Ok(closed) => closed,
        Err(e) => {
            // The closure stays in the database and is retried on the next startup.
            eprintln!(
                "Failed to close thread {} for scheduled closure: {e:?}",
                thread.id
            );
            return;
        }
    };

    if let Err(e) = delete_scheduled_closure(&thread.id, pool).await {
        eprintln!(
            "Failed to delete scheduled closure for thread {}: {e:?}",
            thread.id
        );
    }

    if !closed {
        // Already closed by another path, which handled the logs, message and channel.
        return;
    }

    if config.bot.enable_rustmail_logs
        && let Some(logs_channel_id) = config.bot.logs_channel_id
    {
        let panel_url = panel_ticket_url(config, &thread.id);

        let mut params = std::collections::HashMap::new();
        params.insert("username".to_string(), thread.user_name.clone());
        params.insert("user_id".to_string(), thread.user_id.to_string());
        params.insert("panel_url".to_string(), panel_url);

        let _ = MessageBuilder::system_message(ctx, config)
            .translated_content("logs.ticket_closed", Some(&params), None, None)
            .await
            .to_channel(ChannelId::new(logs_channel_id))
            .send(true)
            .await;
    }

    let effective_silent = closure.silent || is_thread_silent(&thread.id, pool).await;
    if !effective_silent && thread.user_id > 0 {
        let _ = MessageBuilder::system_message(ctx, config)
            .content(&config.bot.close_message)
            .to_user(UserId::new(thread.user_id as u64))
            .send(true)
            .await;
    }

    if let Ok(channel_id) = thread.channel_id.parse::<u64>()
        && channel_id != 0
    {
        let _ = ChannelId::new(channel_id).delete(&ctx.http).await;
    }
}

/// Re-arms every scheduled closure after startup; overdue ones fire immediately.
pub async fn hydrate_scheduled_closures(ctx: &Context, config: &Config) {
    let Some(pool) = config.db_pool.as_ref() else {
        return;
    };

    let list = match get_all_scheduled_closures(pool).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to load scheduled closures: {e:?}");
            return;
        }
    };

    for sc in list {
        schedule_one(ctx, config, sc.thread_id, sc.close_at);
    }
}

#[derive(Default)]
pub struct ChannelSnapshot {
    pub category_id: String,
    pub category_name: String,
    pub required_permissions: u64,
}

impl ChannelSnapshot {
    pub async fn take(http: &Http, channel_id: ChannelId) -> Option<Self> {
        let channel = channel_id.to_channel(http).await.ok()?.guild()?;
        Some(Self::of(http, &channel).await)
    }

    pub async fn of(http: &Http, channel: &GuildChannel) -> Self {
        let guild_id = channel.guild_id;
        let category_name = match channel.parent_id {
            Some(parent_id) => parent_id.name(http).await.unwrap_or_default(),
            None => String::new(),
        };

        let everyone_role_id = RoleId::new(guild_id.get());
        let mut required_permissions = guild_id
            .to_partial_guild(http)
            .await
            .ok()
            .and_then(|g| g.roles.get(&everyone_role_id).map(|r| r.permissions.bits()))
            .unwrap_or(0);
        for overwrite in &channel.permission_overwrites {
            if let PermissionOverwriteType::Role(_) = overwrite.kind {
                required_permissions =
                    (required_permissions & !overwrite.deny.bits()) | overwrite.allow.bits();
            }
        }

        Self {
            category_id: channel
                .parent_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
            category_name,
            required_permissions,
        }
    }
}

async fn closing_snapshot(
    http: &Http,
    channel_id: &str,
    closure: &ScheduledClosure,
) -> ChannelSnapshot {
    let current = match channel_id.parse::<u64>() {
        Ok(id) if id != 0 => ChannelSnapshot::take(http, ChannelId::new(id)).await,
        _ => None,
    };
    current.unwrap_or_else(|| ChannelSnapshot {
        category_id: closure.category_id.clone(),
        category_name: closure.category_name.clone(),
        required_permissions: closure.required_permissions.parse().unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::FakeDiscord;
    use serenity::all::Permissions;

    fn closure_scheduled_in(category: ChannelId) -> ScheduledClosure {
        ScheduledClosure {
            thread_id: "ticket".to_string(),
            close_at: 0,
            silent: false,
            closed_by: "staff".to_string(),
            category_id: category.to_string(),
            category_name: "scheduled".to_string(),
            required_permissions: "0".to_string(),
        }
    }

    #[tokio::test]
    async fn a_ticket_channel_records_its_discord_category() {
        let discord = FakeDiscord::start().await;
        let support = discord.add_role(Permissions::empty());
        let category = discord.add_category_visible_to(support);
        let channel = discord.add_ticket_channel(Some(category));

        let snapshot = ChannelSnapshot::take(&discord.http, channel).await.unwrap();

        assert_eq!(snapshot.category_id, category.to_string());
        assert_eq!(snapshot.category_name, format!("category-{category}"));
    }

    #[tokio::test]
    async fn a_deleted_ticket_channel_still_records_its_discord_category() {
        let discord = FakeDiscord::start().await;
        let support = discord.add_role(Permissions::empty());
        let category = discord.add_category_visible_to(support);
        let channel_id = discord.add_ticket_channel(Some(category));
        let channel = channel_id
            .to_channel(&discord.http)
            .await
            .unwrap()
            .guild()
            .unwrap();
        discord.delete_channel(channel_id);

        let snapshot = ChannelSnapshot::of(&discord.http, &channel).await;

        assert_eq!(snapshot.category_id, category.to_string());
        assert_eq!(snapshot.category_name, format!("category-{category}"));
    }

    #[tokio::test]
    async fn a_scheduled_closure_records_the_discord_category_the_ticket_was_moved_to() {
        let discord = FakeDiscord::start().await;
        let support = discord.add_role(Permissions::empty());
        let old_category = discord.add_category_visible_to(support);
        let new_category = discord.add_category_visible_to(support);
        let channel = discord.add_ticket_channel(Some(old_category));
        let closure = closure_scheduled_in(old_category);
        discord.move_channel(channel, new_category);

        let snapshot = closing_snapshot(&discord.http, &channel.to_string(), &closure).await;

        assert_eq!(snapshot.category_id, new_category.to_string());
    }

    #[tokio::test]
    async fn a_scheduled_closure_keeps_the_last_known_discord_category_without_a_channel() {
        let discord = FakeDiscord::start().await;
        let support = discord.add_role(Permissions::empty());
        let category = discord.add_category_visible_to(support);
        let channel = discord.add_ticket_channel(Some(category));
        let closure = closure_scheduled_in(category);
        discord.delete_channel(channel);

        let snapshot = closing_snapshot(&discord.http, &channel.to_string(), &closure).await;

        assert_eq!(snapshot.category_id, category.to_string());
        assert_eq!(snapshot.category_name, "scheduled");
    }
}
