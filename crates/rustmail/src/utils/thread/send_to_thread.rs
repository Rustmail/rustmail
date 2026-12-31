use crate::prelude::config::*;
use crate::prelude::db::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::utils::*;
use crate::types::TicketAuthor;
use chrono::Utc;
use serenity::all::{ChannelId, Context, CreateAttachment, GuildId, Message, UserId};
use std::collections::HashMap;

fn is_animated_image(url: &str) -> bool {
    url.contains(".gif") || url.contains("tenor.com") || url.contains("giphy.com")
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

async fn download_incoming_media(msg: &Message) -> Vec<CreateAttachment> {
    let urls = msg
        .attachments
        .iter()
        .map(|attachment| attachment.url.as_str())
        .chain(link_preview_urls(msg));

    futures::future::join_all(urls.map(download_attachment))
        .await
        .into_iter()
        .flatten()
        .collect()
}

async fn download_attachment(url: &str) -> Option<CreateAttachment> {
    match reqwest::get(url).await {
        Ok(response) => match response.bytes().await {
            Ok(bytes) => {
                let filename = if let Some(last_slash) = url.rfind('/') {
                    let name_part = &url[last_slash + 1..];
                    if let Some(question_mark) = name_part.find('?') {
                        &name_part[..question_mark]
                    } else {
                        name_part
                    }
                } else {
                    "attachment"
                };

                let clean_filename = if filename.is_empty() || filename == "attachment" {
                    "attachment"
                } else {
                    filename
                };

                Some(CreateAttachment::bytes(bytes, clean_filename))
            }
            Err(_) => None,
        },
        Err(_) => None,
    }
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
        None => {
            eprintln!("Database pool is not set in config.");
            return Err(ModmailError::Database(DatabaseError::ConnectionFailed));
        }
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

    let attachments = download_incoming_media(msg).await;

    let thread_id = match get_thread_id_by_user_id(msg.author.id, pool).await {
        Some(thread_id) => thread_id,
        None => {
            eprintln!("Failed to get thread ID");
            return Err(ModmailError::Thread(ThreadError::ThreadNotFound));
        }
    };

    let mut ticket_status = match get_thread_status(&thread_id.clone(), pool).await {
        Some(status) => status,
        None => {
            return Err(validation_failed("Failed to get thread status"));
        }
    };

    ticket_status.last_message_by = TicketAuthor::User;
    ticket_status.last_message_at = Utc::now().timestamp();
    update_thread_status_db(&thread_id.clone(), &ticket_status, &pool.clone()).await?;

    let builder = MessageBuilder::begin_user_incoming(ctx, config, thread_id.clone(), msg)
        .to_thread(channel_id)
        .content(msg.content.clone())
        .add_attachments(attachments)
        .anonymous(is_anonymous);

    let sent_msg = match builder.send_and_record(pool).await {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to send message: {}", e);
            return Err(e);
        }
    };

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

        let attachments = download_incoming_media(&msg).await;

        assert_eq!(linked_site.visits(), 0);
        assert_eq!(attachments.len(), 1);
        assert_eq!(attachments[0].data, b"from discord");
        assert_eq!(attachments[0].filename, "cat.gif");
    }

    #[tokio::test]
    async fn link_preview_without_a_discord_copy_is_skipped() {
        let linked_site = Site::answering(StatusCode::OK, b"from the site").await;
        let msg = message_with_link_preview(json!({
            "url": format!("{}/cat.gif", linked_site.url),
        }));

        let attachments = download_incoming_media(&msg).await;

        assert_eq!(linked_site.visits(), 0);
        assert!(attachments.is_empty());
    }
}
