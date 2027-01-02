use crate::handlers::audit_log::send_audit_log;
use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::errors::*;
use crate::prelude::features::*;
use crate::prelude::i18n::*;
use crate::prelude::utils::*;
use serenity::all::audit_log::{Action, Change};
use serenity::all::{ButtonStyle, ChannelAction};
use serenity::{
    all::{AuditLogEntry, ChannelId, Context, EventHandler, GuildId, UserId},
    async_trait,
};

pub struct GuildModerationHandler {
    pub config: Config,
}

impl GuildModerationHandler {
    pub fn new(config: &Config) -> Self {
        Self {
            config: config.clone(),
        }
    }
}

async fn manage_creating_ticket_via_opening_thread(
    ctx: &Context,
    config: &Config,
    guild_id: GuildId,
    channel_id: ChannelId,
) {
    let channel_id_inner = {
        let Some(guild) = ctx.cache.guild(guild_id) else {
            return;
        };
        let Some(channel) = guild.channels.get(&channel_id) else {
            return;
        };

        if config.bot.is_dual_mode() && config.bot.is_community_guild(channel.guild_id.get()) {
            return;
        }
        if !config.thread.create_ticket_by_create_channel {
            return;
        }

        let expected_category = config.thread.inbox_category_id;
        if let Some(parent_id) = channel.parent_id {
            if parent_id.get() != expected_category {
                return;
            }
        } else {
            return;
        }

        channel.id
    };

    if let Some(pool) = &config.db_pool
        && found_or_logged(get_thread_by_channel_id(&channel_id_inner.to_string(), pool).await)
            .is_some()
    {
        return;
    }

    let yes = get_translated_message(config, "general.yes", None, None, None, None).await;
    let no = get_translated_message(config, "general.no", None, None, None, None).await;
    let res_button = make_buttons(&[
        (
            yes.as_ref(),
            "ticket:wants_to_create",
            ButtonStyle::Success,
            false,
        ),
        (
            no.as_ref(),
            "ticket:dont_create",
            ButtonStyle::Danger,
            false,
        ),
    ]);

    let _ = MessageBuilder::system_message(ctx, config)
        .translated_content("thread.ask_create_ticket", None, None, None)
        .await
        .components(res_button)
        .to_channel(channel_id_inner)
        .send(true)
        .await;
}

fn is_bot_channel_rename(entry: &AuditLogEntry, bot_id: UserId) -> bool {
    let Action::Channel(ChannelAction::Update) = entry.action else {
        return false;
    };
    if entry.user_id != bot_id {
        return false;
    }
    match entry.changes.as_deref() {
        Some(changes) if !changes.is_empty() => changes
            .iter()
            .all(|change| matches!(change, Change::Name { .. })),
        _ => false,
    }
}

#[async_trait]
impl EventHandler for GuildModerationHandler {
    async fn guild_audit_log_entry_create(
        &self,
        ctx: Context,
        entry: AuditLogEntry,
        guild_id: GuildId,
    ) {
        if let Action::Channel(ChannelAction::Create) = entry.action
            && entry.user_id != ctx.cache.current_user().id
        {
            let channel_id = match entry.target_id {
                Some(id) => ChannelId::new(id.get()),
                None => return,
            };
            manage_creating_ticket_via_opening_thread(&ctx, &self.config, guild_id, channel_id)
                .await;
        }

        if !self.config.bot.enable_discord_logs {
            return;
        }

        let logs_channel_id = match self.config.bot.logs_channel_id {
            Some(channel_id) => channel_id,
            None => return,
        };

        if self.config.logs.hide_ticket_rename_logs
            && is_bot_channel_rename(&entry, ctx.cache.current_user().id)
        {
            return;
        }

        let user = match entry.user_id.to_user(ctx.clone()).await {
            Ok(user) => user,
            Err(_) => {
                eprintln!("Unable to get User from user_id for showing logs");
                return;
            }
        };

        send_audit_log(&ctx, &self.config, &entry, &user, guild_id, logs_channel_id).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    const BOT_ID: u64 = 100;
    const STAFF_ID: u64 = 200;
    const CHANNEL_CREATE: u8 = 10;
    const CHANNEL_UPDATE: u8 = 11;

    fn entry(action_type: u8, user_id: u64, changes: Value) -> AuditLogEntry {
        serde_json::from_value(json!({
            "id": "1",
            "target_id": "42",
            "action_type": action_type,
            "user_id": user_id.to_string(),
            "changes": changes,
        }))
        .expect("valid audit log entry")
    }

    fn name_change() -> Value {
        json!({ "key": "name", "old_value": "🔴・user・1m", "new_value": "🔴・user・2m" })
    }

    fn topic_change() -> Value {
        json!({ "key": "topic", "old_value": "old", "new_value": "new" })
    }

    fn bot_id() -> UserId {
        UserId::new(BOT_ID)
    }

    #[test]
    fn bot_name_only_update_is_a_rename() {
        let entry = entry(CHANNEL_UPDATE, BOT_ID, json!([name_change()]));
        assert!(is_bot_channel_rename(&entry, bot_id()));
    }

    #[test]
    fn staff_rename_is_kept() {
        let entry = entry(CHANNEL_UPDATE, STAFF_ID, json!([name_change()]));
        assert!(!is_bot_channel_rename(&entry, bot_id()));
    }

    #[test]
    fn bot_update_touching_more_than_the_name_is_kept() {
        let entry = entry(
            CHANNEL_UPDATE,
            BOT_ID,
            json!([name_change(), topic_change()]),
        );
        assert!(!is_bot_channel_rename(&entry, bot_id()));
    }

    #[test]
    fn bot_update_without_changes_is_kept() {
        let entry = entry(CHANNEL_UPDATE, BOT_ID, json!([]));
        assert!(!is_bot_channel_rename(&entry, bot_id()));
    }

    #[test]
    fn bot_channel_creation_is_kept() {
        let entry = entry(CHANNEL_CREATE, BOT_ID, json!([name_change()]));
        assert!(!is_bot_channel_rename(&entry, bot_id()));
    }
}
