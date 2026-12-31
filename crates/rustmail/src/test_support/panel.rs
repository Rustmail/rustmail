use super::*;
use crate::config::{Config, ServerMode, load_config};
use crate::prelude::api::*;
use crate::prelude::types::*;
use rustmail_types::api::panel_permissions::PanelPermission;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};
use uuid::Uuid;

pub struct Panel {
    pub discord: FakeDiscord,
    pub db: TestDb,
    pub url: String,
    pub config_path: std::path::PathBuf,
}

impl Panel {
    pub async fn start() -> Self {
        Self::start_on(FakeDiscord::start().await, |_| {}).await
    }

    pub async fn start_on(discord: FakeDiscord, configure: impl FnOnce(&mut Config)) -> Self {
        let db = test_db().await;

        let example_config = concat!(env!("CARGO_MANIFEST_DIR"), "/../../config.example.toml");
        let mut config = load_config(example_config).expect("example config");
        config.bot.mode = ServerMode::Single {
            guild_id: discord.guild_id,
        };
        config.bot.panel_super_admin_users = Vec::new();
        config.bot.panel_super_admin_roles = Vec::new();
        configure(&mut config);

        let (command_tx, _) = tokio::sync::mpsc::channel(1);
        let config_path =
            std::env::temp_dir().join(format!("rustmail-test-{}.toml", Uuid::new_v4()));
        let state = BotState {
            config_path: config_path.display().to_string(),
            config: Some(config),
            status: BotStatus::Stopped,
            db_pool: Some(db.pool.clone()),
            command_tx,
            bot_http: Some(discord.http.clone()),
            bot_context: Arc::new(RwLock::new(None)),
            maintenance_mode: Arc::default(),
            presence_status: Arc::default(),
        };
        let url = serve(create_api_router(Arc::new(Mutex::new(state)))).await;

        Self {
            discord,
            db,
            url,
            config_path,
        }
    }

    pub async fn grant(&self, user_id: u64, permission: PanelPermission) {
        sqlx::query(
            "INSERT INTO panel_permissions (subject_type, subject_id, permission, granted_by, granted_at) VALUES ('user', ?, ?, 'test', 0)",
        )
        .bind(user_id.to_string())
        .bind(permission.as_str())
        .execute(&self.db.pool)
        .await
        .expect("grant permission");
    }

    pub async fn sign_in(&self, user_id: u64) -> String {
        let session_id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO sessions_panel (session_id, user_id, access_token, expires_at) VALUES (?, ?, 'token', ?)",
        )
        .bind(&session_id)
        .bind(user_id.to_string())
        .bind(i64::MAX)
        .execute(&self.db.pool)
        .await
        .expect("insert session");
        format!("session_id={session_id}")
    }
}
