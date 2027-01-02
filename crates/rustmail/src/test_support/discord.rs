use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{Value, json};
use serenity::all::{ApplicationId, ChannelId, Http, HttpBuilder, Permissions};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

pub fn unique_id() -> u64 {
    const DISCORD_EPOCH: i64 = 1_420_070_400_000;
    let milliseconds = (Utc::now().timestamp_millis() - DISCORD_EPOCH) as u64;
    (milliseconds << 22) + NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

pub async fn serve(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind test server");
    let address = listener.local_addr().expect("test server address");
    tokio::spawn(async move { axum::serve(listener, app).await });
    format!("http://{address}")
}

pub const APPLICATION_ID: u64 = 1;

const EPHEMERAL: u64 = 1 << 6;

struct WrittenMessage {
    id: u64,
    channel_id: u64,
    payload: Value,
    only_visible_to: Option<u64>,
}

impl WrittenMessage {
    fn as_read_back(&self) -> Value {
        let mut author = user(APPLICATION_ID);
        author["bot"] = json!(true);
        let content = self.payload["content"].as_str().unwrap_or_default();
        let mut message = message(self.id, self.channel_id, author, content);
        if self.payload["message_reference"].is_object() {
            message["message_reference"] = self.payload["message_reference"].clone();
        }
        message
    }
}

struct StartedInteraction {
    channel_id: u64,
    user_id: u64,
    answer: InteractionAnswer,
    showed_public_thinking: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum InteractionAnswer {
    Missing,
    Thinking { private: bool },
    Given,
}

struct Guild {
    id: u64,
    owner_id: u64,
    roles: Vec<Value>,
    members: HashMap<u64, Value>,
    channels: HashMap<u64, Value>,
    dm_channels: HashMap<u64, ChannelId>,
    read_only_channels: HashSet<u64>,
    new_channels_are_read_only: bool,
    written_messages: Vec<WrittenMessage>,
    received_messages: HashMap<u64, Value>,
    received_messages_are_unreadable: bool,
    interactions: HashMap<String, StartedInteraction>,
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
            dm_channels: HashMap::new(),
            read_only_channels: HashSet::new(),
            new_channels_are_read_only: false,
            written_messages: Vec::new(),
            received_messages: HashMap::new(),
            received_messages_are_unreadable: false,
            interactions: HashMap::new(),
        }));

        let app = Router::new()
            .route("/api/v10/guilds/{guild}", get(get_guild))
            .route("/api/v10/guilds/{guild}/roles", get(get_roles))
            .route(
                "/api/v10/guilds/{guild}/channels",
                get(get_channels).post(create_channel),
            )
            .route("/api/v10/guilds/{guild}/members/{user}", get(get_member))
            .route("/api/v10/channels/{channel}", get(get_channel))
            .route(
                "/api/v10/channels/{channel}/messages",
                get(get_messages).post(create_message),
            )
            .route(
                "/api/v10/channels/{channel}/messages/{message}",
                get(get_message).patch(edit_message).delete(delete_message),
            )
            .route(
                "/api/v10/interactions/{interaction}/{token}/callback",
                post(answer_interaction),
            )
            .route(
                "/api/v10/webhooks/{application}/{token}",
                post(follow_up_interaction),
            )
            .route(
                "/api/v10/webhooks/{application}/{token}/messages/@original",
                delete(delete_interaction_answer),
            )
            .route("/api/v10/users/@me/channels", post(open_dm_channel))
            .route("/api/v10/users/{user}", get(get_user))
            .with_state(guild.clone());
        let url = serve(app).await;

        let http = HttpBuilder::new("token")
            .application_id(ApplicationId::new(APPLICATION_ID))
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
        self.written_messages_where(|_| true)
    }

    pub fn written_messages_in(&self, channel_id: ChannelId) -> Vec<Value> {
        self.written_messages_where(|message| {
            message.channel_id == channel_id.get() && message.only_visible_to.is_none()
        })
    }

    pub fn messages_only_visible_to(&self, user_id: u64) -> Vec<Value> {
        self.written_messages_where(|message| message.only_visible_to == Some(user_id))
    }

    pub fn shows_thinking(&self) -> bool {
        let guild = self.guild.lock().unwrap();
        guild
            .interactions
            .values()
            .any(|interaction| matches!(interaction.answer, InteractionAnswer::Thinking { .. }))
    }

    pub fn ever_showed_public_thinking(&self) -> bool {
        let guild = self.guild.lock().unwrap();
        guild
            .interactions
            .values()
            .any(|interaction| interaction.showed_public_thinking)
    }

    pub fn start_interaction(&self, channel_id: ChannelId, user_id: u64) -> String {
        let token = format!("token-{}", unique_id());
        self.guild.lock().unwrap().interactions.insert(
            token.clone(),
            StartedInteraction {
                channel_id: channel_id.get(),
                user_id,
                answer: InteractionAnswer::Missing,
                showed_public_thinking: false,
            },
        );
        token
    }

    fn written_messages_where(&self, wanted: impl Fn(&WrittenMessage) -> bool) -> Vec<Value> {
        let guild = self.guild.lock().unwrap();
        guild
            .written_messages
            .iter()
            .filter(|message| wanted(message))
            .map(|message| message.payload.clone())
            .collect()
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
        self.guild.lock().unwrap().add_ticket_channel(category)
    }

    pub fn channels_in(&self, discord_category: ChannelId) -> Vec<ChannelId> {
        let guild = self.guild.lock().unwrap();
        guild
            .channels
            .iter()
            .filter(|(_, channel)| channel["parent_id"] == json!(discord_category.to_string()))
            .map(|(id, _)| ChannelId::new(*id))
            .collect()
    }

    pub fn dm_channel_with(&self, user_id: u64) -> ChannelId {
        self.guild.lock().unwrap().dm_channel_with(user_id)
    }

    pub fn write_dm_from(&self, user_id: u64, fields: Value) -> Value {
        let id = unique_id();
        let mut guild = self.guild.lock().unwrap();
        let dm_channel = guild.dm_channel_with(user_id).get();
        let mut dm = message(id, dm_channel, user(user_id), "");
        for (field, value) in fields.as_object().expect("message fields") {
            dm[field] = value.clone();
        }
        guild.received_messages.insert(id, dm.clone());
        dm
    }

    pub fn add_staff_member(&self) -> u64 {
        let sees_the_inbox = self.add_role(Permissions::VIEW_CHANNEL);
        self.add_member(&[sees_the_inbox])
    }

    pub fn write_from(&self, user_id: u64, channel_id: ChannelId, content: &str) -> Value {
        let id = unique_id();
        let mut written = message(id, channel_id.get(), user(user_id), content);
        written["guild_id"] = json!(self.guild_id.to_string());
        self.guild
            .lock()
            .unwrap()
            .received_messages
            .insert(id, written.clone());
        written
    }

    pub fn delete_received_messages(&self) {
        self.guild.lock().unwrap().received_messages.clear();
    }

    pub fn make_received_messages_unreadable(&self) {
        self.guild.lock().unwrap().received_messages_are_unreadable = true;
    }

    pub fn make_received_messages_readable(&self) {
        self.guild.lock().unwrap().received_messages_are_unreadable = false;
    }

    pub fn move_channel(&self, channel_id: ChannelId, category: ChannelId) {
        let mut guild = self.guild.lock().unwrap();
        let channel = guild.channels.get_mut(&channel_id.get()).expect("channel");
        channel["parent_id"] = json!(category.to_string());
    }

    pub fn make_new_channels_read_only(&self) {
        self.guild.lock().unwrap().new_channels_are_read_only = true;
    }

    pub fn refuse_dms_to(&self, user_id: u64) {
        let mut guild = self.guild.lock().unwrap();
        let dm_channel = guild.dm_channel_with(user_id).get();
        guild.read_only_channels.insert(dm_channel);
    }

    pub fn delete_channel(&self, channel_id: ChannelId) {
        self.guild
            .lock()
            .unwrap()
            .channels
            .remove(&channel_id.get());
    }
}

impl Guild {
    fn add_ticket_channel(&mut self, category: Option<ChannelId>) -> ChannelId {
        let id = unique_id();
        let channel = json!({
            "id": id.to_string(),
            "type": 0,
            "guild_id": self.id.to_string(),
            "name": format!("ticket-{id}"),
            "position": 0,
            "parent_id": category.map(|id| id.to_string()),
            "permission_overwrites": [],
        });
        self.channels.insert(id, channel);
        ChannelId::new(id)
    }

    fn dm_channel_with(&mut self, user_id: u64) -> ChannelId {
        if let Some(channel_id) = self.dm_channels.get(&user_id) {
            return *channel_id;
        }
        let id = unique_id();
        self.channels.insert(
            id,
            json!({
                "id": id.to_string(),
                "type": 1,
                "last_message_id": null,
                "recipients": [user(user_id)],
            }),
        );
        self.dm_channels.insert(user_id, ChannelId::new(id));
        ChannelId::new(id)
    }
}

pub fn user(id: u64) -> Value {
    json!({ "id": id.to_string(), "username": format!("user-{id}"), "discriminator": "0" })
}

pub fn message(id: u64, channel_id: u64, author: Value, content: &str) -> Value {
    json!({
        "id": id.to_string(),
        "channel_id": channel_id.to_string(),
        "author": author,
        "content": content,
        "timestamp": Utc::now().to_rfc3339(),
        "edited_timestamp": null,
        "tts": false,
        "mention_everyone": false,
        "mentions": [],
        "mention_roles": [],
        "attachments": [],
        "embeds": [],
        "pinned": false,
        "type": 0,
    })
}

pub fn large_file() -> Value {
    file(
        "video.mp4",
        8 * 1024 * 1024 + 1,
        "http://127.0.0.1:9/video.mp4",
    )
}

pub fn file(name: &str, size: u32, url: &str) -> Value {
    json!({
        "id": unique_id().to_string(),
        "filename": name,
        "size": size,
        "url": url,
        "proxy_url": url,
    })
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
        "user": user(id),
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
    let guild_channels = guild
        .channels
        .values()
        .filter(|c| c["guild_id"].is_string());
    Json(json!(guild_channels.collect::<Vec<_>>()))
}

async fn create_channel(
    State(guild): State<SharedGuild>,
    Json(request): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let mut guild = guild.lock().unwrap();
    let discord_category = request["parent_id"]
        .as_str()
        .and_then(|id| id.parse().ok())
        .expect("parent_id");
    if !guild.channels.contains_key(&discord_category) {
        return refused(StatusCode::BAD_REQUEST, 50035);
    }
    let channel_id = guild.add_ticket_channel(Some(ChannelId::new(discord_category)));
    if guild.new_channels_are_read_only {
        guild.read_only_channels.insert(channel_id.get());
    }
    (
        StatusCode::CREATED,
        Json(guild.channels[&channel_id.get()].clone()),
    )
}

async fn get_member(
    State(guild): State<SharedGuild>,
    Path((_, user_id)): Path<(u64, u64)>,
) -> (StatusCode, Json<Value>) {
    found_or(guild.lock().unwrap().members.get(&user_id), 10007)
}

async fn get_user(Path(user_id): Path<u64>) -> Json<Value> {
    Json(user(user_id))
}

async fn get_channel(
    State(guild): State<SharedGuild>,
    Path(channel_id): Path<u64>,
) -> (StatusCode, Json<Value>) {
    found_or(guild.lock().unwrap().channels.get(&channel_id), 10003)
}

async fn open_dm_channel(
    State(guild): State<SharedGuild>,
    Json(request): Json<Value>,
) -> Json<Value> {
    let user_id = request["recipient_id"]
        .as_str()
        .and_then(|id| id.parse().ok())
        .expect("recipient_id");
    let mut guild = guild.lock().unwrap();
    let channel_id = guild.dm_channel_with(user_id);
    Json(guild.channels[&channel_id.get()].clone())
}

async fn get_message(
    State(guild): State<SharedGuild>,
    Path((_, message_id)): Path<(u64, u64)>,
) -> (StatusCode, Json<Value>) {
    let guild = guild.lock().unwrap();
    if guild.received_messages_are_unreadable {
        return refused(StatusCode::SERVICE_UNAVAILABLE, 0);
    }
    found_or(guild.received_messages.get(&message_id), 10008)
}

#[derive(Deserialize)]
struct WantedMessages {
    after: u64,
    limit: usize,
}

async fn get_messages(
    State(guild): State<SharedGuild>,
    Path(channel_id): Path<u64>,
    Query(wanted): Query<WantedMessages>,
) -> (StatusCode, Json<Value>) {
    let guild = guild.lock().unwrap();
    if guild.received_messages_are_unreadable {
        return refused(StatusCode::SERVICE_UNAVAILABLE, 0);
    }
    let received = guild
        .received_messages
        .iter()
        .filter(|(_, message)| message["channel_id"] == json!(channel_id.to_string()))
        .map(|(id, message)| (*id, message.clone()));
    let written = guild
        .written_messages
        .iter()
        .filter(|message| message.channel_id == channel_id)
        .map(|message| (message.id, message.as_read_back()));

    let mut messages: Vec<(u64, Value)> = received
        .chain(written)
        .filter(|(id, _)| *id > wanted.after)
        .collect();
    messages.sort_by_key(|(id, _)| *id);
    messages.truncate(wanted.limit);
    let newest_first = messages.into_iter().rev().map(|(_, message)| message);
    (StatusCode::OK, Json(newest_first.collect()))
}

async fn answer_interaction(
    State(guild): State<SharedGuild>,
    Path((_, token)): Path<(u64, String)>,
    Json(response): Json<Value>,
) -> (StatusCode, Json<Value>) {
    const MESSAGE: u64 = 4;
    const THINKING: u64 = 5;
    const INTERACTION_ALREADY_ACKNOWLEDGED: u32 = 40060;

    let mut guild = guild.lock().unwrap();
    let interaction = guild.interactions.get_mut(&token).expect("interaction");
    if interaction.answer != InteractionAnswer::Missing {
        return refused(StatusCode::BAD_REQUEST, INTERACTION_ALREADY_ACKNOWLEDGED);
    }
    let private = is_ephemeral(&response["data"]);
    let only_visible_to = private.then_some(interaction.user_id);
    let channel_id = interaction.channel_id;
    let kind = response["type"].as_u64().expect("response type");
    interaction.showed_public_thinking = kind == THINKING && !private;
    interaction.answer = match kind {
        THINKING => InteractionAnswer::Thinking { private },
        _ => InteractionAnswer::Given,
    };
    if kind == MESSAGE {
        guild.written_messages.push(WrittenMessage {
            id: unique_id(),
            channel_id,
            payload: response["data"].clone(),
            only_visible_to,
        });
    }
    (StatusCode::NO_CONTENT, Json(Value::Null))
}

async fn follow_up_interaction(
    State(guild): State<SharedGuild>,
    Path((_, token)): Path<(u64, String)>,
    Json(payload): Json<Value>,
) -> (StatusCode, Json<Value>) {
    const UNKNOWN_WEBHOOK: u32 = 10015;

    let mut guild = guild.lock().unwrap();
    let interaction = guild.interactions.get_mut(&token).expect("interaction");
    let private = match interaction.answer {
        InteractionAnswer::Missing => return refused(StatusCode::NOT_FOUND, UNKNOWN_WEBHOOK),
        InteractionAnswer::Thinking { private } => private,
        InteractionAnswer::Given => is_ephemeral(&payload),
    };
    interaction.answer = InteractionAnswer::Given;
    let only_visible_to = private.then_some(interaction.user_id);
    let channel_id = interaction.channel_id;
    let id = unique_id();
    let content = payload["content"].as_str().unwrap_or_default();
    let message = message(id, channel_id, user(APPLICATION_ID), content);
    guild.written_messages.push(WrittenMessage {
        id,
        channel_id,
        payload,
        only_visible_to,
    });
    (StatusCode::OK, Json(message))
}

async fn delete_interaction_answer(
    State(guild): State<SharedGuild>,
    Path((_, token)): Path<(u64, String)>,
) -> (StatusCode, Json<Value>) {
    let mut guild = guild.lock().unwrap();
    let interaction = guild.interactions.get_mut(&token).expect("interaction");
    match interaction.answer {
        InteractionAnswer::Thinking { .. } => {
            interaction.answer = InteractionAnswer::Given;
            (StatusCode::NO_CONTENT, Json(Value::Null))
        }
        InteractionAnswer::Missing | InteractionAnswer::Given => found_or(None, 10008),
    }
}

fn is_ephemeral(payload: &Value) -> bool {
    payload["flags"].as_u64().unwrap_or_default() & EPHEMERAL != 0
}

async fn delete_message(
    State(guild): State<SharedGuild>,
    Path((_, message_id)): Path<(u64, u64)>,
) -> (StatusCode, Json<Value>) {
    let mut guild = guild.lock().unwrap();
    let count = guild.written_messages.len();
    guild
        .written_messages
        .retain(|message| message.id != message_id);
    let was_received = guild.received_messages.remove(&message_id).is_some();
    if was_received || guild.written_messages.len() < count {
        (StatusCode::NO_CONTENT, Json(Value::Null))
    } else {
        found_or(None, 10008)
    }
}

async fn create_message(
    State(guild): State<SharedGuild>,
    Path(channel_id): Path<u64>,
    body: Bytes,
) -> (StatusCode, Json<Value>) {
    write_message(&guild, channel_id, unique_id(), payload_of(&body))
}

fn payload_of(body: &[u8]) -> Value {
    serde_json::from_slice(body).unwrap_or_else(|_| payload_with_files(body))
}

fn payload_with_files(multipart: &[u8]) -> Value {
    const PAYLOAD: &str = "name=\"payload_json\"\r\n\r\n";
    const FILE_NAME: &str = "filename=\"";
    let text = String::from_utf8_lossy(multipart);
    let (_, payload) = text.split_once(PAYLOAD).expect("payload of a message");
    let (payload, _) = payload.split_once("\r\n--").expect("end of the payload");
    let mut payload: Value = serde_json::from_str(payload).expect("JSON payload");
    let file_names = text
        .split(FILE_NAME)
        .skip(1)
        .filter_map(|rest| rest.split('"').next());
    payload["sent_files"] = file_names.collect();
    payload
}

async fn edit_message(
    State(guild): State<SharedGuild>,
    Path((channel_id, message_id)): Path<(u64, u64)>,
    Json(written): Json<Value>,
) -> (StatusCode, Json<Value>) {
    write_message(&guild, channel_id, message_id, written)
}

fn write_message(
    guild: &SharedGuild,
    channel_id: u64,
    message_id: u64,
    payload: Value,
) -> (StatusCode, Json<Value>) {
    let mut guild = guild.lock().unwrap();
    if !guild.channels.contains_key(&channel_id) {
        return found_or(None, 10003);
    }
    if guild.read_only_channels.contains(&channel_id) {
        return refused(StatusCode::FORBIDDEN, 50013);
    }
    let content = payload["content"].as_str().unwrap_or_default();
    let message = message(message_id, channel_id, user(1), content);
    guild.written_messages.push(WrittenMessage {
        id: message_id,
        channel_id,
        payload,
        only_visible_to: None,
    });
    (StatusCode::OK, Json(message))
}

fn found_or(value: Option<&Value>, error_code: u32) -> (StatusCode, Json<Value>) {
    match value {
        Some(value) => (StatusCode::OK, Json(value.clone())),
        None => refused(StatusCode::NOT_FOUND, error_code),
    }
}

fn refused(status: StatusCode, error_code: u32) -> (StatusCode, Json<Value>) {
    (
        status,
        Json(json!({ "code": error_code, "message": "Refused" })),
    )
}
