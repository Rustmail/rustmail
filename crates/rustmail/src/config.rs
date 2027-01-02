use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use serenity::all::GuildId;
use serenity::http::Http;
use sqlx::SqlitePool;
use std::fs;
use std::net::UdpSocket;
use std::sync::Arc;

pub use rustmail_types::*;
#[derive(Debug, Clone)]
pub struct Config {
    pub bot: BotConfig,
    pub command: CommandConfig,
    pub thread: ThreadConfig,
    pub language: LanguageConfig,
    pub error_handling: ErrorHandlingConfig,
    pub notifications: NotificationsConfig,
    pub reminders: ReminderConfig,
    pub logs: LogsConfig,
    pub updates: UpdateConfig,

    pub db_pool: Option<SqlitePool>,
    pub error_handler: Option<Arc<ErrorHandler>>,
    pub thread_locks:
        Arc<std::sync::Mutex<std::collections::HashMap<u64, Arc<tokio::sync::Mutex<()>>>>>,
}

fn get_local_ip() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("1.1.1.1:80").ok()?;
    Some(socket.local_addr().ok()?.ip().to_string())
}

pub fn resolve_config_path(default: &str) -> String {
    std::env::var("RUSTMAIL_CONFIG_PATH").unwrap_or_else(|_| default.to_string())
}

pub fn resolve_db_path(default: &str) -> String {
    std::env::var("RUSTMAIL_DATABASE_URL")
        .or_else(|_| std::env::var("RUSTMAIL_DB_PATH"))
        .unwrap_or_else(|_| default.to_string())
}

pub fn resolve_bind_address(default: &str) -> String {
    std::env::var("RUSTMAIL_BIND_ADDRESS").unwrap_or_else(|_| default.to_string())
}

pub fn resolve_port(default: u16) -> u16 {
    std::env::var("RUSTMAIL_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(default)
}

pub struct EnvOverrides {
    token: Option<String>,
    client_secret: Option<String>,
    client_id: Option<u64>,
}

impl EnvOverrides {
    pub fn from_env() -> Self {
        let non_empty = |name| std::env::var(name).ok().filter(|value| !value.is_empty());
        Self {
            token: non_empty("RUSTMAIL_BOT_TOKEN"),
            client_secret: non_empty("RUSTMAIL_BOT_CLIENT_SECRET"),
            client_id: non_empty("RUSTMAIL_BOT_CLIENT_ID").and_then(|id| id.parse().ok()),
        }
    }

    fn apply(&self, bot: &mut BotConfig) {
        if let Some(token) = &self.token {
            bot.token = token.clone();
        }
        if let Some(client_secret) = &self.client_secret {
            bot.client_secret = client_secret.clone();
        }
        if let Some(client_id) = self.client_id {
            bot.client_id = client_id;
        }
    }

    fn replace_with_file_values(&self, bot: &mut BotConfig, file: Option<&BotConfig>) {
        if self.token.as_ref() == Some(&bot.token) {
            bot.token = file.map(|file| file.token.clone()).unwrap_or_default();
        }
        if self.client_secret.as_ref() == Some(&bot.client_secret) {
            bot.client_secret = file
                .map(|file| file.client_secret.clone())
                .unwrap_or_default();
        }
        if self.client_id == Some(bot.client_id)
            && let Some(file) = file
        {
            bot.client_id = file.client_id;
        }
    }
}

fn read_config_file(path: &str) -> Option<ConfigResponse> {
    let content = fs::read_to_string(path).ok()?;
    match toml::from_str(&content) {
        Ok(config) => Some(config),
        Err(e) => {
            eprintln!("Failed to parse config.toml: {}", e);
            None
        }
    }
}

pub fn load_config(path: &str) -> Option<Config> {
    let mut config_response = read_config_file(path)?;

    EnvOverrides::from_env().apply(&mut config_response.bot);

    let mut bot = config_response.bot;
    if bot.ip.is_none() {
        bot.ip = get_local_ip();
    }

    if u64::from_str_radix(&config_response.thread.user_message_color, 16).is_err() {
        eprintln!(
            "Incorrect user message color in the config.toml! Please put a color in hex format!"
        );
        return None;
    }

    if u64::from_str_radix(&config_response.thread.staff_message_color, 16).is_err() {
        eprintln!(
            "Incorrect staff message color in the config.toml! Please put a color in hex format!"
        );
        return None;
    }

    if u64::from_str_radix(&config_response.reminders.embed_color, 16).is_err() {
        eprintln!(
            "Incorrect reminder embed color in the config.toml! Please put a color in hex format!"
        );
        return None;
    }

    if let Err(e) = bot.validate_logs_config() {
        eprintln!("Invalid logs configuration: {}", e);
        return None;
    }

    if let Err(e) = bot.validate_features_config() {
        eprintln!("Invalid features configuration: {}", e);
        return None;
    }

    let default_language = config_response
        .language
        .default_language
        .parse()
        .unwrap_or_else(|unavailable: String| {
            eprintln!("Warning: {unavailable}. Rustmail starts in English.");
            Language::English
        });
    config_response.language.default_language = default_language.code().to_string();
    let error_handler = Arc::new(ErrorHandler::with_language(default_language));

    Some(Config {
        bot,
        command: config_response.command,
        thread: config_response.thread,
        language: config_response.language,
        error_handling: config_response.error_handling,
        notifications: config_response.notifications,
        reminders: config_response.reminders,
        logs: config_response.logs,
        updates: config_response.updates,
        db_pool: None,
        error_handler: Some(error_handler),
        thread_locks: Arc::new(std::sync::Mutex::new(std::collections::HashMap::new())),
    })
}

pub fn validate_config(config: &Config) -> Result<(), String> {
    if u64::from_str_radix(&config.thread.user_message_color, 16).is_err() {
        return Err("Invalid user message color format (must be hex)".to_string());
    }

    if u64::from_str_radix(&config.thread.staff_message_color, 16).is_err() {
        return Err("Invalid staff message color format (must be hex)".to_string());
    }

    if u64::from_str_radix(&config.reminders.embed_color, 16).is_err() {
        return Err("Invalid reminder embed color format (must be hex)".to_string());
    }

    config.bot.validate_logs_config()?;
    config.bot.validate_features_config()?;

    if config.updates.check_interval_hours == 0 {
        return Err("Update check interval must be at least 1 hour".to_string());
    }

    config.language.default_language.parse::<Language>()?;

    Ok(())
}

pub async fn save_edited_config(
    config: &Config,
    path: &str,
    overrides: &EnvOverrides,
) -> Result<(), String> {
    let file = read_config_file(path);
    let mut config = config.clone();
    overrides.replace_with_file_values(&mut config.bot, file.as_ref().map(|file| &file.bot));
    save_config_with_backup(&config, path).await
}

pub async fn save_config_with_backup(config: &Config, path: &str) -> Result<(), String> {
    if std::path::Path::new(path).exists() {
        let backup_path = format!("{}.backup", path);
        fs::copy(path, &backup_path).map_err(|e| format!("Failed to create backup: {}", e))?;
    }

    let config_response = ConfigResponse {
        bot: config.bot.clone(),
        command: config.command.clone(),
        thread: config.thread.clone(),
        language: config.language.clone(),
        error_handling: config.error_handling.clone(),
        notifications: config.notifications.clone(),
        reminders: config.reminders.clone(),
        logs: config.logs.clone(),
        updates: config.updates.clone(),
    };

    let toml_content = toml::to_string_pretty(&config_response)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;

    fs::write(path, toml_content).map_err(|e| format!("Failed to write config file: {}", e))?;

    Ok(())
}

pub trait LanguageConfigExt {
    fn get_default_language(&self) -> Language;
}

impl LanguageConfigExt for LanguageConfig {
    fn get_default_language(&self) -> Language {
        self.default_language.parse().unwrap_or_default()
    }
}

impl Config {
    pub async fn validate_servers(&self, http: &Http) -> Result<(), String> {
        match &self.bot.mode {
            ServerMode::Single { guild_id } => {
                let guild_id = GuildId::new(*guild_id);
                if guild_id.to_partial_guild(http).await.is_err() {
                    return Err(format!("Serveur principal introuvable: {}", guild_id));
                }
            }
            ServerMode::Dual {
                community_guild_id,
                staff_guild_id,
            } => {
                let community_guild_id = GuildId::new(*community_guild_id);
                let staff_guild_id = GuildId::new(*staff_guild_id);

                if let Err(e) = community_guild_id.to_partial_guild(http).await {
                    eprintln!("Error fetching community guild: {}", e);
                    return Err(format!(
                        "Serveur communautaire introuvable: {}",
                        community_guild_id
                    ));
                }

                if staff_guild_id.to_partial_guild(http).await.is_err() {
                    return Err(format!("Serveur staff introuvable: {}", staff_guild_id));
                }

                if community_guild_id == staff_guild_id {
                    return Err(
                        "Les serveurs communautaire et staff doivent être différents".to_string(),
                    );
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG_WITHOUT_UPDATES: &str = r#"
[bot]
token = "token"
status = "status"
welcome_message = "welcome"
close_message = "close"
typing_proxy_from_user = true
typing_proxy_from_staff = true
enable_rustmail_logs = false
enable_discord_logs = false
enable_features = false
enable_panel = true
client_id = 1
client_secret = "secret"
redirect_url = "http://localhost/api/auth/callback"

[bot.mode]
type = "single"
guild_id = 1

[command]
prefix = "!"

[thread]
inbox_category_id = 1
embedded_message = true
user_message_color = "5865F2"
staff_message_color = "ED4245"
system_message_color = "FEE75C"
block_quote = true
time_to_close_thread = 0
create_ticket_by_create_channel = false
close_on_leave = true
auto_archive_duration = 1440

[language]
default_language = "en"

[error_handling]
auto_delete_error_messages = false

[notifications]
show_success_on_edit = true
show_partial_success_on_edit = true
show_failure_on_edit = true
show_success_on_reply = true
show_success_on_delete = true
show_success = true
show_error = true

[reminders]
embed_color = "ffcc00"

[logs]
show_log_on_edit = true
show_log_on_delete = true
"#;

    #[test]
    fn config_without_updates_section_uses_defaults() {
        let config: ConfigResponse =
            toml::from_str(CONFIG_WITHOUT_UPDATES).expect("config without [updates] must parse");

        assert_eq!(config.updates, UpdateConfig::default());
        assert!(config.updates.enabled);
        assert_eq!(config.updates.check_interval_hours, 6);
        assert_eq!(config.updates.notify_channel_id, None);
    }

    #[test]
    fn updates_section_round_trips_through_toml() {
        let mut config: ConfigResponse = toml::from_str(CONFIG_WITHOUT_UPDATES).unwrap();
        config.updates.enabled = false;
        config.updates.check_interval_hours = 24;
        config.updates.notify_channel_id = Some(42);

        let serialized = toml::to_string_pretty(&config).expect("config must serialize");
        let reparsed: ConfigResponse = toml::from_str(&serialized).expect("config must reparse");

        assert_eq!(reparsed.updates, config.updates);
    }

    #[test]
    fn example_config_parses() {
        let example = include_str!("../../../config.example.toml");
        toml::from_str::<ConfigResponse>(example).expect("config.example.toml must parse");
    }

    struct ConfigFile {
        path: String,
    }

    impl ConfigFile {
        fn create() -> Self {
            Self::containing(CONFIG_WITHOUT_UPDATES)
        }

        fn with_default_language(name: &str) -> Self {
            Self::containing(&CONFIG_WITHOUT_UPDATES.replace(
                r#"default_language = "en""#,
                &format!(r#"default_language = "{name}""#),
            ))
        }

        fn containing(content: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("rustmail-test-{}.toml", uuid::Uuid::new_v4()))
                .display()
                .to_string();
            fs::write(&path, content).expect("write test configuration");
            Self { path }
        }

        fn bot(&self) -> BotConfig {
            let content = fs::read_to_string(&self.path).expect("read test configuration");
            toml::from_str::<ConfigResponse>(&content)
                .expect("parse test configuration")
                .bot
        }
    }

    impl Drop for ConfigFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.path);
            let _ = fs::remove_file(format!("{}.backup", self.path));
        }
    }

    fn all_overrides() -> EnvOverrides {
        EnvOverrides {
            token: Some("token from the environment".to_string()),
            client_secret: Some("secret from the environment".to_string()),
            client_id: Some(99),
        }
    }

    #[tokio::test]
    async fn values_from_the_environment_are_not_written_to_the_file() {
        let file = ConfigFile::create();
        let mut config = load_config(&file.path).expect("load test configuration");
        all_overrides().apply(&mut config.bot);
        config.bot.status = "edited".to_string();

        save_edited_config(&config, &file.path, &all_overrides())
            .await
            .expect("save");

        let saved = file.bot();
        assert_eq!(saved.status, "edited");
        assert_eq!(saved.token, "token");
        assert_eq!(saved.client_secret, "secret");
        assert_eq!(saved.client_id, 1);
    }

    #[tokio::test]
    async fn values_typed_by_an_admin_are_written_to_the_file() {
        let file = ConfigFile::create();
        let mut config = load_config(&file.path).expect("load test configuration");
        config.bot.token = "typed token".to_string();
        config.bot.client_secret = "typed secret".to_string();
        config.bot.client_id = 7;

        save_edited_config(&config, &file.path, &all_overrides())
            .await
            .expect("save");

        let saved = file.bot();
        assert_eq!(saved.token, "typed token");
        assert_eq!(saved.client_secret, "typed secret");
        assert_eq!(saved.client_id, 7);
    }

    #[tokio::test]
    async fn secrets_from_the_environment_stay_out_of_a_new_file() {
        let file = ConfigFile::create();
        let mut config = load_config(&file.path).expect("load test configuration");
        all_overrides().apply(&mut config.bot);
        fs::remove_file(&file.path).expect("remove test configuration");

        save_edited_config(&config, &file.path, &all_overrides())
            .await
            .expect("save");

        let saved = file.bot();
        assert_eq!(saved.token, "");
        assert_eq!(saved.client_secret, "");
        assert_eq!(saved.client_id, 99);
    }

    fn language_started_with(name: &str) -> Language {
        let file = ConfigFile::with_default_language(name);
        let config = load_config(&file.path).expect("load test configuration");
        config.language.get_default_language()
    }

    #[test]
    fn a_file_with_the_removed_language_settings_still_loads() {
        let file = ConfigFile::containing(&CONFIG_WITHOUT_UPDATES.replace(
            "[language]",
            "[language]\nfallback_language = \"de\"\nsupported_languages = [\"en\", \"es\"]",
        ));

        assert!(load_config(&file.path).is_some());
    }

    #[test]
    fn a_file_with_the_removed_error_settings_still_loads() {
        let file = ConfigFile::containing(&CONFIG_WITHOUT_UPDATES.replace(
            "[error_handling]",
            "[error_handling]\nshow_detailed_errors = true\nlog_errors = true\nsend_error_embeds = true\ndisplay_errors = false",
        ));

        assert!(load_config(&file.path).is_some());
    }

    #[test]
    fn the_loaded_language_is_the_code_of_the_one_in_use() {
        let code_for = |name| {
            let file = ConfigFile::with_default_language(name);
            let config = load_config(&file.path).expect("load test configuration");
            config.language.default_language
        };

        assert_eq!(code_for("Français"), "fr");
        assert_eq!(code_for("es"), "en");
    }

    #[test]
    fn a_language_that_is_not_offered_is_named_with_the_ones_that_are() {
        assert_eq!(
            "es".parse::<Language>(),
            Err("Language 'es' is not available, use one of: en, fr".to_string())
        );
    }

    #[test]
    fn the_server_starts_in_its_default_language_when_it_is_offered() {
        assert_eq!(language_started_with("en"), Language::English);
        assert_eq!(language_started_with("fr"), Language::French);
    }

    #[test]
    fn a_default_language_that_is_not_offered_starts_in_english() {
        assert_eq!(language_started_with("es"), Language::English);
        assert_eq!(language_started_with("klingon"), Language::English);
    }
}
