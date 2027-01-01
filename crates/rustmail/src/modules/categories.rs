use crate::modules::threads::create_or_get_thread_for_user;
use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::utils::*;
use chrono::Utc;
use serenity::all::{
    ButtonStyle, ChannelId, ComponentInteraction, Context, CreateAllowedMentions,
    CreateInteractionResponse, CreateInteractionResponseMessage, CreateMessage, Message, MessageId,
    ReactionType, RoleId, UserId,
};
use serenity::builder::{CreateActionRow, CreateButton};
use serenity::http::HttpError;
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::sync::LazyLock;
use tokio::time::{Duration, sleep};

pub const CATEGORY_BUTTON_MAX_PER_ROW: usize = 5;
pub const CATEGORY_BUTTON_MAX_ROWS: usize = 5;

#[expect(clippy::disallowed_methods, reason = "becomes a Notice in #653")]
fn build_category_components(
    categories: &[TicketCategory],
    default_label: &str,
) -> Vec<CreateActionRow> {
    let mut buttons: Vec<CreateButton> = Vec::new();

    for cat in categories.iter().take(CATEGORY_BUTTON_HARD_LIMIT) {
        let mut btn = CreateButton::new(format!("category:pick:{}", cat.id))
            .label(cat.name.clone())
            .style(ButtonStyle::Primary);
        if let Some(emoji) = cat.emoji.as_deref()
            && let Some(react) = parse_emoji(emoji)
        {
            btn = btn.emoji(react);
        }
        buttons.push(btn);
    }

    buttons.push(
        CreateButton::new("category:default")
            .label(default_label.to_string())
            .style(ButtonStyle::Secondary),
    );

    let mut rows: Vec<CreateActionRow> = Vec::new();
    for chunk in buttons.chunks(CATEGORY_BUTTON_MAX_PER_ROW) {
        if rows.len() >= CATEGORY_BUTTON_MAX_ROWS {
            break;
        }
        rows.push(CreateActionRow::Buttons(chunk.to_vec()));
    }
    rows
}

fn parse_emoji(raw: &str) -> Option<ReactionType> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed.parse::<ReactionType>().ok()
}

pub async fn maybe_start_category_selection(ctx: &Context, config: &Config, msg: &Message) -> bool {
    let pool = match &config.db_pool {
        Some(p) => p,
        None => return false,
    };

    let settings = match get_category_settings(pool).await {
        Ok(s) => s,
        Err(_) => return false,
    };
    if !settings.enabled {
        return false;
    }

    if let Ok(Some(_)) = get_pending_selection(msg.author.id.get() as i64, pool).await {
        match append_queued_message(msg.author.id.get() as i64, &msg.id.to_string(), pool).await {
            Ok(_) => return true,
            Err(err) => {
                eprintln!(
                    "failed to append queued message for user {} and message {}: {}",
                    msg.author.id.get(),
                    msg.id,
                    err
                );
                return false;
            }
        }
    }

    let categories = match list_enabled_categories(pool).await {
        Ok(c) => c,
        Err(_) => return false,
    };
    if categories.is_empty() {
        return false;
    }

    let timeout_minutes = (settings.selection_timeout_s / 60).max(1);
    let mut params = HashMap::new();
    params.insert("timeout_minutes".to_string(), timeout_minutes.to_string());

    let default_label = get_translated_message(
        config,
        "category.default_button_label",
        None,
        Some(msg.author.id),
        None,
        None,
    )
    .await;

    let components = build_category_components(&categories, &default_label);

    let sent = MessageBuilder::system_message(ctx, config)
        .translated_content(
            "category.prompt_message",
            Some(&params),
            Some(msg.author.id),
            None,
        )
        .await
        .to_user(msg.author.id)
        .components(components)
        .send(true)
        .await;

    let prompt = match sent {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to send category prompt: {e:?}");
            return false;
        }
    };

    let now = Utc::now().timestamp();
    let expires_at = now + settings.selection_timeout_s;
    let dm_channel_id = prompt.channel_id.to_string();

    if let Err(e) = upsert_pending_selection(
        msg.author.id.get() as i64,
        &prompt.id.to_string(),
        &dm_channel_id,
        now,
        expires_at,
        &[msg.id.to_string()],
        pool,
    )
    .await
    {
        eprintln!("Failed to persist pending selection: {e:?}");
        return false;
    }

    schedule_category_timeout(ctx, config, msg.author.id.get() as i64, expires_at);
    true
}

/// One selection timeout per user id.
static CATEGORY_TIMEOUTS: LazyLock<KeyedTasks<i64>> = LazyLock::new(KeyedTasks::new);

pub fn schedule_category_timeout(ctx: &Context, config: &Config, user_id: i64, expires_at: i64) {
    let ctx_clone = ctx.clone();
    let config_clone = config.clone();
    let now = Utc::now().timestamp();
    let delay = (expires_at - now).max(0) as u64;

    CATEGORY_TIMEOUTS.spawn(user_id, async move {
        if delay > 0 {
            sleep(Duration::from_secs(delay)).await;
        }
        let pool = match config_clone.db_pool.as_ref() {
            Some(p) => p,
            None => return,
        };
        if let Ok(Some(pending)) = get_pending_selection(user_id, pool).await {
            if pending.expires_at <= Utc::now().timestamp() {
                if let Err(e) =
                    finalize_with_category(&ctx_clone, &config_clone, user_id, None).await
                {
                    eprintln!("Failed to finalize expired selection: {e:?}");
                }
            } else {
                schedule_category_timeout(&ctx_clone, &config_clone, user_id, pending.expires_at);
            }
        }
    });
}

pub async fn finalize_with_category(
    ctx: &Context,
    config: &Config,
    user_id: i64,
    category_id: Option<&str>,
) -> ModmailResult<()> {
    let pool = match &config.db_pool {
        Some(p) => p,
        None => return Ok(()),
    };

    let user_mutex = get_thread_lock(config, user_id as u64);
    let _guard = user_mutex.lock().await;

    let delivery = open_ticket_with_waiting_messages(ctx, config, pool, user_id, category_id).await;
    let cleared = delete_pending_selection(user_id, pool).await;
    if delivery.is_err() {
        tell_user_message_not_delivered(ctx, config, UserId::new(user_id as u64)).await;
    }
    delivery.and(cleared.map(drop))
}

async fn open_ticket_with_waiting_messages(
    ctx: &Context,
    config: &Config,
    pool: &SqlitePool,
    user_id: i64,
    category_id: Option<&str>,
) -> ModmailResult<()> {
    let pending = match get_pending_selection(user_id, pool).await? {
        Some(p) => p,
        None => return Ok(()),
    };

    let user = UserId::new(user_id as u64);

    let (discord_override, ticket_cat_id) = if let Some(id) = category_id {
        match get_category_by_id(id, pool).await? {
            Some(cat) if cat.enabled => {
                let parent = cat.discord_category_id.parse::<u64>().ok();
                (parent, Some(cat.id.clone()))
            }
            Some(cat) => {
                eprintln!(
                    "Selected category {} is disabled; falling back to default inbox",
                    cat.id
                );
                (None, None)
            }
            None => (None, None),
        }
    } else {
        (None, None)
    };

    let (target_channel_id, is_new) = create_or_get_thread_for_user(
        ctx,
        config,
        user,
        discord_override,
        ticket_cat_id.as_deref(),
    )
    .await?;

    if is_new
        && let Some(cat_id) = ticket_cat_id.as_deref()
        && let Err(e) = mention_category_roles(ctx, pool, target_channel_id, cat_id).await
    {
        eprintln!("Failed to mention category roles: {e:?}");
    }

    let dm_channel = ChannelId::new(pending.dm_channel_id.parse::<u64>().unwrap_or(0));
    let mut delivery = Ok(());
    for message_id in pending
        .queued_msg_ids
        .iter()
        .flat_map(|id| id.parse::<u64>())
    {
        let message_id = MessageId::new(message_id);
        if let Err(e) =
            deliver_waiting_message(ctx, config, dm_channel, message_id, target_channel_id).await
        {
            eprintln!("Failed to forward queued DM message: {e:?}");
            delivery = Err(e);
        }
    }

    delivery
}

async fn deliver_waiting_message(
    ctx: &Context,
    config: &Config,
    dm_channel: ChannelId,
    message_id: MessageId,
    ticket: ChannelId,
) -> ModmailResult<()> {
    let message = match dm_channel.message(&ctx.http, message_id).await {
        Ok(message) => message,
        Err(e) if is_unknown_message(&e) => return Ok(()),
        Err(e) => return Err(e.into()),
    };
    send_to_thread(ctx, ticket, &message, config, false).await?;
    Ok(())
}

fn is_unknown_message(error: &serenity::Error) -> bool {
    const UNKNOWN_MESSAGE: isize = 10008;
    matches!(
        error,
        serenity::Error::Http(HttpError::UnsuccessfulRequest(response))
            if response.error.code == UNKNOWN_MESSAGE
    )
}

pub async fn handle_category_component_interaction(
    ctx: &Context,
    config: &Config,
    interaction: &ComponentInteraction,
) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
    let custom_id = &interaction.data.custom_id;
    if !custom_id.starts_with("category:") {
        return Ok(false);
    }

    let _ = interaction
        .create_response(
            &ctx.http,
            CreateInteractionResponse::UpdateMessage(
                CreateInteractionResponseMessage::new().components(vec![]),
            ),
        )
        .await;

    let user_id = interaction.user.id.get() as i64;

    let category_id: Option<String> = if custom_id == "category:default" {
        None
    } else if let Some(rest) = custom_id.strip_prefix("category:pick:") {
        Some(rest.to_string())
    } else {
        return Ok(true);
    };

    finalize_with_category(ctx, config, user_id, category_id.as_deref()).await?;
    Ok(true)
}

#[expect(clippy::disallowed_methods, reason = "pings roles without any text")]
async fn mention_category_roles(
    ctx: &Context,
    pool: &SqlitePool,
    channel_id: ChannelId,
    category_id: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let role_ids = list_category_role_ids(category_id, pool).await?;
    if role_ids.is_empty() {
        return Ok(());
    }

    let parsed: Vec<RoleId> = role_ids
        .iter()
        .filter_map(|s| s.parse::<u64>().ok().map(RoleId::new))
        .collect();
    if parsed.is_empty() {
        return Ok(());
    }

    let content = parsed
        .iter()
        .map(|r| format!("<@&{}>", r.get()))
        .collect::<Vec<_>>()
        .join(" ");

    let msg = CreateMessage::new()
        .content(content)
        .allowed_mentions(CreateAllowedMentions::new().roles(parsed.clone()));

    channel_id.send_message(&ctx.http, msg).await?;
    Ok(())
}

pub async fn hydrate_pending_category_selections(ctx: &Context, config: &Config) {
    let Some(pool) = config.db_pool.as_ref() else {
        return;
    };
    let list = match list_all_pending_selections(pool).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to load pending category selections: {e:?}");
            return;
        }
    };
    for pending in list {
        if pending.expires_at <= Utc::now().timestamp() {
            if let Err(e) = finalize_with_category(ctx, config, pending.user_id, None).await {
                eprintln!("Failed to hydrate-finalize pending selection: {e:?}");
            }
        } else {
            schedule_category_timeout(ctx, config, pending.user_id, pending.expires_at);
        }
    }
}
