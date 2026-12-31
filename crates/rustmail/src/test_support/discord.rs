use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde_json::{Value, json};
use serenity::all::{ChannelId, Http, HttpBuilder, Permissions};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

static NEXT_ID: AtomicU64 = AtomicU64::new(100_000);

pub fn unique_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

pub async fn serve(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind test server");
    let address = listener.local_addr().expect("test server address");
    tokio::spawn(async move { axum::serve(listener, app).await });
    format!("http://{address}")
}

struct Guild {
    id: u64,
    owner_id: u64,
    roles: Vec<Value>,
    members: HashMap<u64, Value>,
    channels: HashMap<u64, Value>,
    written_messages: Vec<Value>,
}

type SharedGuild = Arc<Mutex<Guild>>;

pub struct FakeDiscord {
    guild: SharedGuild,
    pub guild_id: u64,
    pub owner_id: u64,
    pub url: String,
    pub http: Arc<Http>,
}

impl FakeDiscord {
    pub async fn start() -> Self {
        let guild_id = unique_id();
        let owner_id = unique_id();
        let guild = Arc::new(Mutex::new(Guild {
            id: guild_id,
            owner_id,
            roles: vec![role(guild_id, Permissions::empty())],
            members: HashMap::from([(owner_id, member(owner_id, &[]))]),
            channels: HashMap::new(),
            written_messages: Vec::new(),
        }));

        let app = Router::new()
            .route("/api/v10/guilds/{guild}", get(get_guild))
            .route("/api/v10/guilds/{guild}/roles", get(get_roles))
            .route("/api/v10/guilds/{guild}/channels", get(get_channels))
            .route("/api/v10/guilds/{guild}/members/{user}", get(get_member))
            .route("/api/v10/channels/{channel}", get(get_channel))
            .route("/api/v10/channels/{channel}/messages", post(create_message))
            .route(
                "/api/v10/channels/{channel}/messages/{message}",
                patch(edit_message),
            )
            .with_state(guild.clone());
        let url = serve(app).await;

        let http = HttpBuilder::new("token")
            .proxy(&url)
            .ratelimiter_disabled(true)
            .build();

        Self {
            guild,
            guild_id,
            owner_id,
            url,
            http: Arc::new(http),
        }
    }

    pub fn written_messages(&self) -> Vec<Value> {
        self.guild.lock().unwrap().written_messages.clone()
    }

    pub fn add_role(&self, permissions: Permissions) -> u64 {
        let id = unique_id();
        self.guild.lock().unwrap().roles.push(role(id, permissions));
        id
    }

    pub fn add_member(&self, roles: &[u64]) -> u64 {
        let id = unique_id();
        let mut guild = self.guild.lock().unwrap();
        guild.members.insert(id, member(id, roles));
        id
    }

    pub fn add_category_visible_to(&self, role_id: u64) -> ChannelId {
        let view_channel = Permissions::VIEW_CHANNEL.bits().to_string();
        self.add_category(json!([
            { "id": self.guild_id.to_string(), "type": 0, "allow": "0", "deny": view_channel },
            { "id": role_id.to_string(), "type": 0, "allow": view_channel, "deny": "0" },
        ]))
    }

    pub fn add_category_without_overwrites(&self) -> ChannelId {
        self.add_category(json!([]))
    }

    fn add_category(&self, permission_overwrites: Value) -> ChannelId {
        let id = unique_id();
        self.guild.lock().unwrap().channels.insert(
            id,
            json!({
                "id": id.to_string(),
                "type": 4,
                "guild_id": self.guild_id.to_string(),
                "name": format!("category-{id}"),
                "position": 0,
                "permission_overwrites": permission_overwrites,
            }),
        );
        ChannelId::new(id)
    }

    pub fn add_ticket_channel(&self, category: Option<ChannelId>) -> ChannelId {
        let id = unique_id();
        let mut guild = self.guild.lock().unwrap();
        let channel = json!({
            "id": id.to_string(),
            "type": 0,
            "guild_id": guild.id.to_string(),
            "name": format!("ticket-{id}"),
            "position": 0,
            "parent_id": category.map(|id| id.to_string()),
            "permission_overwrites": [],
        });
        guild.channels.insert(id, channel);
        ChannelId::new(id)
    }

    pub fn move_channel(&self, channel_id: ChannelId, category: ChannelId) {
        let mut guild = self.guild.lock().unwrap();
        let channel = guild.channels.get_mut(&channel_id.get()).expect("channel");
        channel["parent_id"] = json!(category.to_string());
    }

    pub fn delete_channel(&self, channel_id: ChannelId) {
        self.guild
            .lock()
            .unwrap()
            .channels
            .remove(&channel_id.get());
    }
}

fn role(id: u64, permissions: Permissions) -> Value {
    json!({
        "id": id.to_string(),
        "name": format!("role-{id}"),
        "color": 0,
        "colors": { "primary_color": 0, "secondary_color": null, "tertiary_color": null },
        "hoist": false,
        "managed": false,
        "mentionable": false,
        "permissions": permissions.bits().to_string(),
        "position": 0,
    })
}

fn member(id: u64, roles: &[u64]) -> Value {
    json!({
        "user": { "id": id.to_string(), "username": format!("user-{id}"), "discriminator": "0" },
        "roles": roles.iter().map(u64::to_string).collect::<Vec<_>>(),
        "joined_at": "2026-01-01T00:00:00+00:00",
        "deaf": false,
        "mute": false,
        "flags": 0,
    })
}

async fn get_guild(State(guild): State<SharedGuild>) -> Json<Value> {
    let guild = guild.lock().unwrap();
    Json(json!({
        "id": guild.id.to_string(),
        "name": "staff",
        "owner_id": guild.owner_id.to_string(),
        "afk_timeout": 60,
        "verification_level": 0,
        "default_message_notifications": 0,
        "explicit_content_filter": 0,
        "roles": guild.roles,
        "emojis": [],
        "features": [],
        "mfa_level": 0,
        "system_channel_flags": 0,
        "premium_tier": 0,
        "preferred_locale": "en-US",
        "nsfw_level": 0,
        "stickers": [],
        "premium_progress_bar_enabled": false,
    }))
}

async fn get_roles(State(guild): State<SharedGuild>) -> Json<Value> {
    Json(json!(guild.lock().unwrap().roles))
}

async fn get_channels(State(guild): State<SharedGuild>) -> Json<Value> {
    let guild = guild.lock().unwrap();
    Json(json!(guild.channels.values().collect::<Vec<_>>()))
}

async fn get_member(
    State(guild): State<SharedGuild>,
    Path((_, user_id)): Path<(u64, u64)>,
) -> (StatusCode, Json<Value>) {
    found_or(guild.lock().unwrap().members.get(&user_id), 10007)
}

async fn get_channel(
    State(guild): State<SharedGuild>,
    Path(channel_id): Path<u64>,
) -> (StatusCode, Json<Value>) {
    found_or(guild.lock().unwrap().channels.get(&channel_id), 10003)
}

async fn create_message(
    State(guild): State<SharedGuild>,
    Path(channel_id): Path<u64>,
    Json(written): Json<Value>,
) -> Json<Value> {
    write_message(&guild, channel_id, unique_id(), written)
}

async fn edit_message(
    State(guild): State<SharedGuild>,
    Path((channel_id, message_id)): Path<(u64, u64)>,
    Json(written): Json<Value>,
) -> Json<Value> {
    write_message(&guild, channel_id, message_id, written)
}

fn write_message(
    guild: &SharedGuild,
    channel_id: u64,
    message_id: u64,
    written: Value,
) -> Json<Value> {
    let message = json!({
        "id": message_id.to_string(),
        "channel_id": channel_id.to_string(),
        "author": { "id": "1", "username": "bot", "discriminator": "0" },
        "content": written["content"],
        "timestamp": "2026-01-01T00:00:00+00:00",
        "edited_timestamp": null,
        "tts": false,
        "mention_everyone": false,
        "mentions": [],
        "mention_roles": [],
        "attachments": [],
        "embeds": [],
        "pinned": false,
        "type": 0,
    });
    guild.lock().unwrap().written_messages.push(written);
    Json(message)
}

fn found_or(value: Option<&Value>, error_code: u32) -> (StatusCode, Json<Value>) {
    match value {
        Some(value) => (StatusCode::OK, Json(value.clone())),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "code": error_code, "message": "Unknown" })),
        ),
    }
}
