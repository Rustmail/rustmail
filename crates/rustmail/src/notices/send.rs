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

pub async fn send_private_followup(
    http: &Http,
    config: &Config,
    interaction_token: &str,
    notice: &Notice,
) {
    let answer = notice.to_private_followup(config.language.get_default_language());
    if let Err(error) = http
        .create_followup_message(interaction_token, &answer, Vec::new())
        .await
    {
        eprintln!("Failed to answer an interaction privately: {error}");
    }
}
