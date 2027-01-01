use crate::prelude::config::*;

pub fn single_guild_config(guild_id: u64) -> Config {
    let example_config = concat!(env!("CARGO_MANIFEST_DIR"), "/../../config.example.toml");
    let mut config = load_config(example_config).expect("example config");
    config.bot.mode = ServerMode::Single { guild_id };
    config.bot.panel_super_admin_users = Vec::new();
    config.bot.panel_super_admin_roles = Vec::new();
    config
}
