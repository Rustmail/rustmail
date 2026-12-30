use crate::prelude::api::*;
use serenity::all::{ChannelId, GuildId, Http, Permissions, UserId};
use std::sync::Arc;

pub async fn is_admin_or_owner(user_id: &str, guild_id: u64, bot_http: Arc<Http>) -> bool {
    let cache = get_admin_cache();
    if let Some(is_admin) = cache.get(user_id).await {
        return is_admin;
    }

    let user_id_num = match user_id.parse::<u64>() {
        Ok(id) => id,
        Err(_) => return false,
    };
    let guild_id_obj = GuildId::new(guild_id);
    let user_id_obj = UserId::new(user_id_num);

    let guild = match guild_id_obj.to_partial_guild(bot_http.clone()).await {
        Ok(g) => g,
        Err(_) => return false,
    };

    if guild.owner_id == user_id_obj {
        cache.insert(user_id.to_string(), true).await;
        return true;
    }

    let member = match guild_id_obj.member(bot_http.clone(), user_id_obj).await {
        Ok(m) => m,
        Err(_) => {
            cache.insert(user_id.to_string(), false).await;
            return false;
        }
    };

    let is_admin = member.roles.iter().any(|role_id| {
        guild
            .roles
            .get(role_id)
            .map(|role| role.permissions.contains(Permissions::ADMINISTRATOR))
            .unwrap_or(false)
    });

    cache.insert(user_id.to_string(), is_admin).await;
    is_admin
}

pub async fn get_user_permissions_in_category(
    user_id: &str,
    guild_id: u64,
    category_id: &str,
    bot_http: Arc<Http>,
) -> Option<u64> {
    let cache = get_permissions_cache();
    let cache_key = (user_id.to_string(), category_id.to_string());
    if let Some(perms) = cache.get(&cache_key).await {
        return Some(perms);
    }

    let user_id_num = user_id.parse::<u64>().ok()?;
    let category_id_num = category_id.parse::<u64>().ok()?;
    let guild_id_obj = GuildId::new(guild_id);
    let user_id_obj = UserId::new(user_id_num);
    let channel_id = ChannelId::new(category_id_num);

    let member = match guild_id_obj.member(bot_http.clone(), user_id_obj).await {
        Ok(m) => m,
        Err(_) => return None,
    };

    let guild = guild_id_obj.to_partial_guild(bot_http.clone()).await.ok()?;
    let category = channel_id.to_channel(bot_http).await.ok()?.guild()?;
    let permissions = guild.user_permissions_in(&category, &member).bits();

    cache.insert(cache_key, permissions).await;
    Some(permissions)
}

pub fn can_view_channel(user_permissions: u64) -> bool {
    const VIEW_CHANNEL: u64 = 1 << 10;
    (user_permissions & VIEW_CHANNEL) == VIEW_CHANNEL
}
