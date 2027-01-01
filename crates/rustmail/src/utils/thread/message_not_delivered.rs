use crate::prelude::config::*;
use crate::prelude::utils::*;
use serenity::all::{Context, UserId};

pub async fn tell_user_message_not_delivered(ctx: &Context, config: &Config, user_id: UserId) {
    let notice = MessageBuilder::system_message(ctx, config)
        .translated_content("message.not_delivered", None, Some(user_id), None)
        .await
        .to_user(user_id);
    if let Err(error) = notice.send(false).await {
        eprintln!("Failed to tell a user that their DM was not delivered: {error}");
    }
}
