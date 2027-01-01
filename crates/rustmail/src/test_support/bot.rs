use super::*;
use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::handlers::*;
use serde_json::{Value, json};
use serenity::all::{ChannelId, EventHandler, Interaction};
use std::sync::Arc;

pub const WELCOME: &str = "Welcome";
pub const NOT_DELIVERED: &str = "Your message did not reach the team. You can send it again.";

pub struct Bot {
    pub discord: FakeDiscord,
    pub inbox: ChannelId,
    pub db: TestDb,
    pub config: Config,
}

impl Bot {
    pub async fn start() -> Self {
        let discord = FakeDiscord::start().await;
        let db = test_db().await;
        let inbox = discord.add_category_without_overwrites();
        let mut config = single_guild_config(discord.guild_id);
        config.db_pool = Some(db.pool.clone());
        config.bot.welcome_message = WELCOME.to_string();
        config.thread.inbox_category_id = inbox.get();
        config.thread.embedded_message = true;
        config.thread.block_quote = false;
        Self {
            discord,
            inbox,
            db,
            config,
        }
    }

    pub async fn open_ticket_with(&self, user_id: u64) -> ChannelId {
        let channel_id = self.discord.add_ticket_channel(None);
        let channel = channel_id
            .to_channel(&self.discord.http)
            .await
            .expect("ticket channel")
            .guild()
            .expect("guild channel");
        create_thread_for_user(&channel, user_id as i64, "user", false, &self.db.pool)
            .await
            .expect("open ticket");
        channel_id
    }

    pub async fn offer_category(&self, name: &str) -> ChannelId {
        let discord_category = self.discord.add_category_without_overwrites();
        let pool = &self.db.pool;
        update_category_settings(true, 300, pool)
            .await
            .expect("enable categories");
        create_category(name, None, None, &discord_category.to_string(), pool)
            .await
            .expect("create category");
        discord_category
    }

    pub async fn receive_dm(&self, user_id: u64, content: &str) {
        let dm = self.discord.write_dm_from(user_id, content);
        let dm = serde_json::from_value(dm).expect("direct message");
        let handler = GuildMessagesHandler::new(
            &self.config,
            Arc::new(CommandRegistry::with_disabled(&[])),
            Arc::default(),
        );
        let ctx = event_context(self.discord.http.clone()).await;
        handler.message(ctx, dm).await;
    }

    pub async fn receive_click(&self, user_id: u64, label: &str) {
        let click = self.click_on_last_button(user_id, label);
        let handler = InteractionHandler::new(
            &self.config,
            Arc::new(CommandRegistry::with_disabled(&[])),
            Arc::default(),
            Arc::default(),
        );
        let ctx = event_context(self.discord.http.clone()).await;
        handler.interaction_create(ctx, click).await;
    }

    fn click_on_last_button(&self, user_id: u64, label: &str) -> Interaction {
        let dm_channel = self.discord.dm_channel_with(user_id);
        let button = self
            .discord
            .written_messages_in(dm_channel)
            .iter()
            .rev()
            .find_map(|message| button_labelled(message, label))
            .expect("button");
        let click = json!({
            "id": unique_id().to_string(),
            "application_id": "1",
            "type": 3,
            "data": { "custom_id": button["custom_id"], "component_type": 2 },
            "channel_id": dm_channel.to_string(),
            "user": user(user_id),
            "token": "token",
            "version": 1,
            "message": message(unique_id(), dm_channel.get(), user(1), ""),
            "locale": "en-US",
            "entitlements": [],
            "attachment_size_limit": 10_485_760,
        });
        serde_json::from_value(click).expect("button click")
    }

    pub fn texts_in(&self, channel_id: ChannelId) -> Vec<String> {
        self.discord
            .written_messages_in(channel_id)
            .iter()
            .map(|message| {
                let text = &message["embeds"][0]["description"];
                text.as_str().expect("embed description").to_string()
            })
            .collect()
    }

    pub fn texts_sent_to(&self, user_id: u64) -> Vec<String> {
        self.texts_in(self.discord.dm_channel_with(user_id))
    }
}

fn button_labelled(message: &Value, label: &str) -> Option<Value> {
    message["components"]
        .as_array()?
        .iter()
        .filter_map(|row| row["components"].as_array())
        .flatten()
        .find(|button| button["label"] == label)
        .cloned()
}
