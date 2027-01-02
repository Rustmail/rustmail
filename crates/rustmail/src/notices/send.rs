use super::Notice;
use crate::prelude::config::*;
use crate::prelude::errors::*;
use serenity::all::{
    CreateInteractionResponse, Http, InteractionId, Message, MessageReference, UserId,
};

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

pub async fn send_to_user(
    http: &Http,
    config: &Config,
    user_id: UserId,
    notice: &Notice,
) -> ModmailResult<Message> {
    let message = notice.to_message(config.language.get_default_language());
    let dm_channel = user_id.create_dm_channel(http).await?;
    Ok(dm_channel.send_message(http, message).await?)
}

pub async fn answer_privately(
    http: &Http,
    config: &Config,
    interaction_id: InteractionId,
    interaction_token: &str,
    notice: &Notice,
) {
    const ALREADY_ACKNOWLEDGED: isize = 40060;

    let acknowledged = http
        .create_interaction_response(
            interaction_id,
            interaction_token,
            &CreateInteractionResponse::Acknowledge,
            Vec::new(),
        )
        .await;
    if let Err(error) = acknowledged
        && discord_error_code(&error) != Some(ALREADY_ACKNOWLEDGED)
    {
        eprintln!("Failed to acknowledge an interaction: {error}");
    }
    send_private_followup(http, config, interaction_token, notice).await;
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
