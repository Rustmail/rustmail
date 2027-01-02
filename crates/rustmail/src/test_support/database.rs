use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use std::path::Path;
use std::time::Duration;
use uuid::Uuid;

pub struct TestDb {
    pub pool: SqlitePool,
    path: std::path::PathBuf,
}

impl TestDb {
    pub async fn reopen(&mut self) {
        self.pool = open(&self.path).await;
    }

    pub async fn cleanup(self) {
        self.pool.close().await;
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", self.path.display()));
        }
    }
}

pub async fn test_db() -> TestDb {
    let path = std::env::temp_dir().join(format!("rustmail-test-{}.sqlite", Uuid::new_v4()));
    let pool = open(&path).await;
    sqlx::migrate!("../../migrations")
        .run(&pool)
        .await
        .expect("run migrations");
    TestDb { pool, path }
}

async fn open(path: &Path) -> SqlitePool {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));
    SqlitePoolOptions::new()
        .max_connections(10)
        .connect_with(options)
        .await
        .expect("open test database")
}
