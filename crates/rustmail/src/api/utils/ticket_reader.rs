use crate::prelude::api::*;
use crate::prelude::config::*;
use serenity::all::{GuildId, Http};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::OnceCell;

const OPEN_TICKET: i64 = 1;

pub struct TicketReader {
    user_id: String,
    guild_id: u64,
    bot_http: Arc<Http>,
    is_bot_admin: bool,
    discord_category_by_channel: OnceCell<HashMap<String, String>>,
}

impl TicketReader {
    pub async fn new(user_id: String, config: &Config, bot_http: Arc<Http>) -> Self {
        let guild_id = config.bot.get_staff_guild_id();
        let is_bot_admin = is_super_admin(&user_id, config, guild_id, bot_http.clone()).await
            || is_admin_or_owner(&user_id, guild_id, bot_http.clone()).await;
        Self {
            user_id,
            guild_id,
            bot_http,
            is_bot_admin,
            discord_category_by_channel: OnceCell::new(),
        }
    }

    pub async fn can_read(
        &self,
        status: i64,
        channel_id: &str,
        recorded_category_id: Option<&str>,
    ) -> bool {
        if self.is_bot_admin {
            return true;
        }

        let discord_category_id = if status == OPEN_TICKET {
            self.current_discord_category(channel_id).await
        } else {
            recorded_category_id.filter(|id| !id.is_empty())
        };

        match discord_category_id {
            Some(id) => self.can_view_discord_category(id).await,
            None => false,
        }
    }

    async fn current_discord_category(&self, channel_id: &str) -> Option<&str> {
        self.discord_category_by_channel
            .get_or_init(|| self.fetch_discord_categories())
            .await
            .get(channel_id)
            .map(String::as_str)
    }

    async fn fetch_discord_categories(&self) -> HashMap<String, String> {
        match GuildId::new(self.guild_id).channels(&self.bot_http).await {
            Ok(channels) => channels
                .into_iter()
                .filter_map(|(id, channel)| Some((id.to_string(), channel.parent_id?.to_string())))
                .collect(),
            Err(e) => {
                eprintln!("Failed to fetch the staff guild channels: {e:?}");
                HashMap::new()
            }
        }
    }

    async fn can_view_discord_category(&self, category_id: &str) -> bool {
        get_user_permissions_in_category(
            &self.user_id,
            self.guild_id,
            category_id,
            self.bot_http.clone(),
        )
        .await
        .is_some_and(can_view_channel)
    }
}
