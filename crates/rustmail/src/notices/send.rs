use super::Notice;
use crate::prelude::config::*;
use serenity::all::{Http, Message, MessageReference};

pub async fn reply_to(
    http: &Http,
    config: &Config,
    message: &Message,
    notice: &Notice,
) -> Option<Message> {
    let message_if_it_still_exists = MessageReference::from(message).fail_if_not_exists(false);
    let answer = notice
        .to_message(config.language.get_default_language())
        .reference_message(message_if_it_still_exists);
    message
        .channel_id
        .send_message(http, answer)
        .await
        .inspect_err(|error| eprintln!("Failed to answer a message: {error}"))
        .ok()
}
