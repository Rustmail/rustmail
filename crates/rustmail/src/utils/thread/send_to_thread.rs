use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::utils::*;
use crate::types::TicketAuthor;
use chrono::Utc;
use futures::future::{join_all, try_join_all};
use reqwest::redirect::Policy;
use serenity::all::{ChannelId, Context, CreateAttachment, GuildId, Message, MessageType, UserId};
use std::collections::HashMap;
use std::time::Duration;

struct DownloadLimits {
    max_bytes: usize,
    timeout: Duration,
}

const MAX_FILE_MEGABYTES: u32 = 8;
const MAX_FILE_BYTES: u32 = MAX_FILE_MEGABYTES * 1024 * 1024;

const FILE_LIMITS: DownloadLimits = DownloadLimits {
    max_bytes: MAX_FILE_BYTES as usize,
    timeout: Duration::from_secs(60),
};

const LINK_PREVIEW_LIMITS: DownloadLimits = DownloadLimits {
    max_bytes: 20 * 1024 * 1024,
    timeout: Duration::from_secs(15),
};

fn is_animated_image(url: &str) -> bool {
    [".gif", "tenor.com", "giphy.com", "klipy.com"]
        .iter()
        .any(|marker| url.contains(marker))
}

fn link_preview_urls(msg: &Message) -> Vec<&str> {
    msg.embeds
        .iter()
        .flat_map(|embed| {
            let image = embed.image.as_ref().map(|i| (&i.url, &i.proxy_url));
            let thumbnail = embed.thumbnail.as_ref().map(|t| (&t.url, &t.proxy_url));
            [image, thumbnail]
        })
        .flatten()
        .filter(|(linked_site_url, _)| is_animated_image(linked_site_url))
        .filter_map(|(_, discord_copy_url)| discord_copy_url.as_deref())
        .collect()
}

async fn download_incoming_media(msg: &Message) -> ModmailResult<Vec<CreateAttachment>> {
    let files = try_join_all(
        msg.attachments
            .iter()
            .map(|file| download(&file.url, &FILE_LIMITS)),
    );
    let link_previews = join_all(
        link_preview_urls(msg)
            .into_iter()
            .map(|url| download(url, &LINK_PREVIEW_LIMITS)),
    );

    let (files, link_previews) = tokio::join!(files, link_previews);
    let mut media = files?;
    media.extend(link_previews.into_iter().flatten());
    Ok(media)
}

fn file_name(url: &str) -> &str {
    let path = url.split('?').next().unwrap_or(url);
    match path.rsplit('/').next() {
        Some(name) if !name.is_empty() => name,
        _ => "attachment",
    }
}

async fn download(url: &str, limits: &DownloadLimits) -> ModmailResult<CreateAttachment> {
    let failed = |error: reqwest::Error| failed_to("download a file")(error.without_url());

    let client = reqwest::Client::builder()
        .redirect(Policy::none())
        .timeout(limits.timeout)
        .build()
        .map_err(failed)?;
    let mut response = client.get(url).send().await.map_err(failed)?;
    if !response.status().is_success() {
        let status = response.status();
        return Err(failed_to("download a file")(status.to_string()));
    }

    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(failed)? {
        if bytes.len() + chunk.len() > limits.max_bytes {
            return Err(failed_to("download a file")("it is too large"));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(CreateAttachment::bytes(bytes, file_name(url)))
}

pub fn refuse_what_cannot_be_forwarded(msg: &Message) -> Result<(), Undelivered> {
    if msg
        .attachments
        .iter()
        .any(|file| file.size > MAX_FILE_BYTES)
    {
        return Err(Undelivered::FileTooLarge {
            max_megabytes: MAX_FILE_MEGABYTES,
        });
    }
    if msg.content.trim().is_empty() && msg.attachments.is_empty() {
        return Err(Undelivered::NeitherTextNorFile);
    }
    Ok(())
}

pub async fn forward_to_ticket(
    ctx: &Context,
    config: &Config,
    ticket: ChannelId,
    msg: &Message,
) -> Result<(), Undelivered> {
    refuse_what_cannot_be_forwarded(msg)?;
    send_to_thread(ctx, ticket, msg, config, false).await?;
    Ok(())
}

pub fn is_written_by_a_user(msg: &Message) -> bool {
    !msg.author.bot && matches!(msg.kind, MessageType::Regular | MessageType::InlineReply)
}

pub async fn send_to_thread(
    ctx: &Context,
    channel_id: ChannelId,
    msg: &Message,
    config: &Config,
    is_anonymous: bool,
) -> ModmailResult<Message> {
    let pool = match &config.db_pool {
        Some(pool) => pool,
        None => return Err(database_connection_failed()),
    };

    if let Ok(user_left) = is_user_left(&channel_id.to_string(), pool).await
        && user_left
    {
        let mut params = HashMap::new();
        params.insert("username".to_string(), msg.author.name.clone());

        let _ = MessageBuilder::user_message(ctx, config, msg.author.id, msg.author.name.clone())
            .translated_content("user.left_server", Some(&params), Some(msg.author.id), None)
            .await
            .to_channel(channel_id)
            .send(true)
            .await;
    }

    let community_guild_id = GuildId::new(config.bot.get_community_guild_id());
    if community_guild_id
        .member(&ctx.http, msg.author.id)
        .await
        .is_err()
    {
        let mut params = HashMap::new();
        params.insert("username".to_string(), msg.author.name.clone());

        let _ = MessageBuilder::user_message(ctx, config, msg.author.id, msg.author.name.clone())
            .translated_content(
                "server.not_in_community",
                Some(&params),
                Some(msg.author.id),
                Some(community_guild_id.get()),
            )
            .await
            .to_channel(channel_id)
            .send(true)
            .await;
    }

    let attachments = download_incoming_media(msg).await?;

    let thread_id = get_thread_id_by_user_id(msg.author.id, pool)
        .await
        .ok_or_else(|| {
            ModmailError::Database(DatabaseError::NotFound(format!(
                "open ticket of user {}",
                msg.author.id
            )))
        })?;

    let mut ticket_status = get_thread_status(&thread_id, pool)
        .await?
        .ok_or_else(|| missing_ticket_status(&thread_id))?;

    ticket_status.last_message_by = TicketAuthor::User;
    ticket_status.last_message_at = Utc::now().timestamp();
    update_thread_status_db(&thread_id.clone(), &ticket_status, &pool.clone()).await?;

    let builder = MessageBuilder::begin_user_incoming(ctx, config, thread_id.clone(), msg)
        .to_thread(channel_id)
        .content(msg.content.clone())
        .add_attachments(attachments)
        .anonymous(is_anonymous);

    let sent_msg = builder.send_and_record(pool).await?;

    let user_id = msg.author.id.get() as i64;
    if let Ok(alerts) = get_staff_alerts_for_user(user_id, pool).await
        && !alerts.is_empty()
    {
        let mut ping_mentions = String::new();
        let mut mentions = Vec::<UserId>::new();
        for staff_id in &alerts {
            ping_mentions.push_str(&format!("<@{}> ", staff_id));
            mentions.push(UserId::new(*staff_id as u64));
        }

        let mut params = HashMap::new();
        params.insert("user".to_string(), msg.author.name.clone());
        let alert_content = get_translated_message(
            config,
            "alert.ping_message",
            Some(&params),
            None,
            None,
            None,
        )
        .await;

        let full_content = format!("{}{}", ping_mentions, alert_content);

        let _ = MessageBuilder::system_message(ctx, config)
            .content(full_content)
            .mention(mentions)
            .to_channel(channel_id)
            .send(true)
            .await;

        let _ = mark_alerts_as_used_batch(&alerts, user_id, pool).await;
    }

    Ok(sent_msg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::serve;
    use axum::Router;
    use axum::http::StatusCode;
    use axum::response::Redirect;
    use serde_json::json;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Site {
        url: String,
        visits: Arc<AtomicUsize>,
    }

    impl Site {
        async fn answering(status: StatusCode, body: &'static [u8]) -> Self {
            let visits = Arc::new(AtomicUsize::new(0));
            let counter = visits.clone();
            let url = serve(Router::new().fallback(move || {
                counter.fetch_add(1, Ordering::SeqCst);
                async move { (status, body) }
            }))
            .await;
            Self { url, visits }
        }

        fn visits(&self) -> usize {
            self.visits.load(Ordering::SeqCst)
        }
    }

    fn message_with_link_preview(image: serde_json::Value) -> Message {
        serde_json::from_value(json!({
            "id": "1",
            "channel_id": "2",
            "author": { "id": "3", "username": "user", "discriminator": "0" },
            "content": "look at this",
            "timestamp": "2026-01-01T00:00:00+00:00",
            "edited_timestamp": null,
            "tts": false,
            "mention_everyone": false,
            "mentions": [],
            "mention_roles": [],
            "attachments": [],
            "embeds": [{ "type": "link", "image": image }],
            "pinned": false,
            "type": 0,
        }))
        .expect("message with a link preview")
    }

    #[tokio::test]
    async fn link_preview_comes_from_discord_and_never_from_the_linked_site() {
        let linked_site = Site::answering(StatusCode::OK, b"from the site").await;
        let discord_copy = Site::answering(StatusCode::OK, b"from discord").await;
        let msg = message_with_link_preview(json!({
            "url": format!("{}/cat.gif", linked_site.url),
            "proxy_url": format!("{}/external/hash/https/example.com/cat.gif", discord_copy.url),
        }));

        let attachments = download_incoming_media(&msg).await.expect("media");

        assert_eq!(linked_site.visits(), 0);
        assert_eq!(attachments.len(), 1);
        assert_eq!(attachments[0].data, b"from discord");
        assert_eq!(attachments[0].filename, "cat.gif");
    }

    #[tokio::test]
    async fn klipy_link_preview_is_attached() {
        let discord_copy = Site::answering(StatusCode::OK, b"from discord").await;
        let msg = message_with_link_preview(json!({
            "url": "https://static2.klipy.com/ii/hash/cat.webp",
            "proxy_url": format!(
                "{}/external/hash/https/static2.klipy.com/ii/hash/cat.webp",
                discord_copy.url
            ),
        }));

        let attachments = download_incoming_media(&msg).await.expect("media");

        assert_eq!(attachments.len(), 1);
        assert_eq!(attachments[0].data, b"from discord");
        assert_eq!(attachments[0].filename, "cat.webp");
    }

    #[tokio::test]
    async fn link_preview_without_a_discord_copy_is_skipped() {
        let linked_site = Site::answering(StatusCode::OK, b"from the site").await;
        let msg = message_with_link_preview(json!({
            "url": format!("{}/cat.gif", linked_site.url),
        }));

        let attachments = download_incoming_media(&msg).await.expect("media");

        assert_eq!(linked_site.visits(), 0);
        assert!(attachments.is_empty());
    }

    fn message_with_discord_copy_at(url: &str) -> Message {
        message_with_link_preview(json!({
            "url": "https://example.com/cat.gif",
            "proxy_url": format!("{url}/cat.gif"),
        }))
    }

    #[tokio::test]
    async fn link_preview_download_does_not_follow_redirects() {
        let internal_service = Site::answering(StatusCode::OK, b"internal").await;
        let target = internal_service.url.clone();
        let redirecting = serve(Router::new().fallback(move || {
            let target = target.clone();
            async move { Redirect::temporary(&target) }
        }))
        .await;

        let attachments = download_incoming_media(&message_with_discord_copy_at(&redirecting))
            .await
            .expect("media");

        assert_eq!(internal_service.visits(), 0);
        assert!(attachments.is_empty());
    }

    #[tokio::test]
    async fn link_preview_error_page_is_not_attached() {
        let missing = Site::answering(StatusCode::NOT_FOUND, b"not found").await;

        let attachments = download_incoming_media(&message_with_discord_copy_at(&missing.url))
            .await
            .expect("media");

        assert!(attachments.is_empty());
    }

    #[tokio::test]
    async fn link_preview_over_the_size_limit_is_not_attached() {
        let site = Site::answering(StatusCode::OK, b"0123456789").await;
        let limit_of = |max_bytes| DownloadLimits {
            max_bytes,
            timeout: Duration::from_secs(5),
        };

        assert!(download(&site.url, &limit_of(10)).await.is_ok());
        assert!(download(&site.url, &limit_of(9)).await.is_err());
    }

    #[tokio::test]
    async fn link_preview_download_gives_up_on_a_silent_server() {
        let silent = serve(Router::new().fallback(|| async {
            tokio::time::sleep(Duration::from_secs(2)).await;
            "too late"
        }))
        .await;
        let limits = DownloadLimits {
            max_bytes: 100,
            timeout: Duration::from_millis(100),
        };

        assert!(download(&silent, &limits).await.is_err());
    }
}
