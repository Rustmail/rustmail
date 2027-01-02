use crate::prelude::config::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::notices::*;
use crate::prelude::utils::*;
use serenity::all::{Context, GuildChannel, Http, User, UserId};
use std::collections::HashMap;

pub async fn send_ticket_welcome(
    ctx: &Context,
    config: &Config,
    channel: &GuildChannel,
    user: &User,
) {
    let params = HashMap::from([("user".to_string(), user.name.clone())]);

    let _ = MessageBuilder::system_message(ctx, config)
        .translated_content(
            "new_thread.welcome_message",
            Some(&params),
            None,
            Some(channel.guild_id.get()),
        )
        .await
        .to_channel(channel.id)
        .send(true)
        .await;
}

pub async fn tell_user_the_team_opened_a_ticket(http: &Http, config: &Config, user_id: UserId) {
    let notice = Notice::Information {
        headline: Text::TheTeamOpenedATicket,
        details: vec![Text::WriteHereToAnswer],
        list: Vec::new(),
        buttons: Vec::new(),
    };
    ok_or_logged(send_to_user(http, config, user_id, &notice).await);
}
