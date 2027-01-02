use crate::prelude::errors::*;
use serenity::all::{ChannelId, Context, PermissionOverwrite};

pub async fn get_category_permissions_overwrites(
    ctx: &Context,
    category_id: ChannelId,
) -> ModmailResult<Vec<PermissionOverwrite>> {
    let channel = category_id.to_channel(&ctx.http).await?;
    let category = channel.category().ok_or_else(|| {
        ModmailError::Discord(DiscordError::ApiError(format!(
            "{category_id} is not a Discord category"
        )))
    })?;
    Ok(category.permission_overwrites)
}
