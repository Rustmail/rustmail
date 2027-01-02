use crate::prelude::config::*;
use crate::prelude::errors::*;
use serenity::all::{Context, GuildId, UserId};

pub async fn is_community_member(
    ctx: &Context,
    config: &Config,
    user_id: UserId,
) -> ModmailResult<bool> {
    const UNKNOWN_MEMBER: isize = 10007;

    let community_guild = GuildId::new(config.bot.get_community_guild_id());
    match community_guild.member(&ctx.http, user_id).await {
        Ok(_) => Ok(true),
        Err(error) if discord_error_code(&error) == Some(UNKNOWN_MEMBER) => Ok(false),
        Err(error) => Err(error.into()),
    }
}
