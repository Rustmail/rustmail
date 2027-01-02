use super::*;
use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::handlers::*;
use crate::prelude::types::*;
use serde_json::{Value, json};
use serenity::all::{ChannelId, EventHandler, Interaction, Message};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub const WELCOME: &str = "Welcome";
pub const FILE_TOO_LARGE: &str =
    "**🚫 Your message was not sent: a file is over 8 MB.**\nSend a smaller file, or a link to it.";
pub const NOT_DELIVERED: &str = "**❌ Your message did not reach the team.**\nSend it again in a few minutes. If it happens again, give this code to the team.";

pub struct Bot {
    pub discord: FakeDiscord,
    pub inbox: ChannelId,
    pub db: TestDb,
    pub config: Config,
    pub maintenance_mode: Arc<AtomicBool>,
}

pub fn registry_without(disabled: &[String], maintenance_mode: Arc<AtomicBool>) -> CommandRegistry {
    let (_, shutdown) = tokio::sync::watch::channel(false);
    let services = CommandServices {
        shutdown: Arc::new(shutdown),
        pagination: PaginationStore::default(),
        maintenance_mode,
    };
    let mut registry = CommandRegistry::with_disabled(disabled);
    register_all(&mut registry, &services);
    registry
}

pub fn every_command() -> CommandRegistry {
    registry_without(&[], Arc::default())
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
            maintenance_mode: Arc::default(),
        }
    }

    fn every_command(&self) -> Arc<CommandRegistry> {
        Arc::new(registry_without(&[], self.maintenance_mode.clone()))
    }

    pub async fn send(&self, interaction: Interaction) {
        let handler = InteractionHandler::new(
            &self.config,
            self.every_command(),
            Arc::default(),
            self.maintenance_mode.clone(),
        );
        let ctx = event_context(self.discord.http.clone()).await;
        handler.interaction_create(ctx, interaction).await;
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

    pub async fn reopen_database(&mut self) {
        self.db.reopen().await;
        self.config.db_pool = Some(self.db.pool.clone());
    }

    pub async fn receive_dm(&self, user_id: u64, content: &str) -> u64 {
        self.receive_dm_with(user_id, json!({ "content": content }))
            .await
    }

    pub async fn receive_dm_with(&self, user_id: u64, fields: Value) -> u64 {
        let dm = self.discord.write_dm_from(user_id, fields);
        let dm: Message = serde_json::from_value(dm).expect("direct message");
        let dm_id = dm.id.get();
        let handler = GuildMessagesHandler::new(
            &self.config,
            Arc::new(CommandRegistry::with_disabled(&[])),
            self.maintenance_mode.clone(),
        );
        let ctx = event_context(self.discord.http.clone()).await;
        handler.message(ctx, dm).await;
        dm_id
    }

    pub async fn receive_text_command(&self, channel_id: ChannelId, content: &str) -> u64 {
        self.receive_text_command_from(self.discord.owner_id, channel_id, content)
            .await
    }

    pub async fn receive_text_command_from(
        &self,
        user_id: u64,
        channel_id: ChannelId,
        content: &str,
    ) -> u64 {
        let typed = self.discord.write_from(user_id, channel_id, content);
        let typed: Message = serde_json::from_value(typed).expect("typed command");
        let typed_id = typed.id.get();
        let handler = GuildMessagesHandler::new(
            &self.config,
            self.every_command(),
            self.maintenance_mode.clone(),
        );
        let ctx = event_context(self.discord.http.clone()).await;
        handler.message(ctx, typed).await;
        typed_id
    }

    pub async fn receive_click(&self, user_id: u64, label: &str) {
        self.send(self.click_on_last_button(user_id, label)).await;
    }

    pub async fn receive_slash_command(
        &self,
        channel_id: ChannelId,
        user_id: u64,
        name: &str,
        options: Value,
    ) {
        let data = json!({ "id": "1", "name": name, "type": 1, "options": options });
        self.receive_guild_interaction(channel_id, user_id, 2, data)
            .await;
    }

    pub async fn receive_click_in(&self, channel_id: ChannelId, user_id: u64, custom_id: &str) {
        let data = json!({ "custom_id": custom_id, "component_type": 2 });
        self.receive_guild_interaction(channel_id, user_id, 3, data)
            .await;
    }

    pub async fn receive_form_in(
        &self,
        channel_id: ChannelId,
        user_id: u64,
        custom_id: &str,
        field: &str,
        typed: &str,
    ) {
        let input = json!({ "type": 4, "custom_id": field, "value": typed });
        let data = json!({
            "custom_id": custom_id,
            "components": [{ "type": 1, "components": [input] }],
        });
        self.receive_guild_interaction(channel_id, user_id, 5, data)
            .await;
    }

    async fn receive_guild_interaction(
        &self,
        channel_id: ChannelId,
        user_id: u64,
        kind: u8,
        data: Value,
    ) {
        let interaction = json!({
            "id": unique_id().to_string(),
            "application_id": APPLICATION_ID.to_string(),
            "type": kind,
            "data": data,
            "guild_id": self.discord.guild_id.to_string(),
            "channel_id": channel_id.to_string(),
            "member": {
                "user": user(user_id),
                "roles": [],
                "joined_at": "2026-01-01T00:00:00+00:00",
                "deaf": false,
                "mute": false,
                "flags": 0,
                "permissions": "0",
            },
            "token": self.discord.start_interaction(channel_id, user_id),
            "version": 1,
            "message": message(unique_id(), channel_id.get(), user(1), ""),
            "locale": "en-US",
            "entitlements": [],
            "attachment_size_limit": 10_485_760,
        });
        self.send(serde_json::from_value(interaction).expect("interaction"))
            .await;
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
            "application_id": APPLICATION_ID.to_string(),
            "type": 3,
            "data": { "custom_id": button["custom_id"], "component_type": 2 },
            "channel_id": dm_channel.to_string(),
            "user": user(user_id),
            "token": self.discord.start_interaction(dm_channel, user_id),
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
                let embedded = message["embeds"][0]["description"].as_str();
                let text = embedded.or(message["content"].as_str());
                text.expect("text of a message").to_string()
            })
            .collect()
    }

    pub fn messages_sent_to(&self, user_id: u64) -> Vec<Value> {
        let dm_channel = self.discord.dm_channel_with(user_id);
        self.discord.written_messages_in(dm_channel)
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
