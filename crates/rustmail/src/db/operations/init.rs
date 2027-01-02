use crate::config::resolve_db_path;
use chrono::{DateTime, Utc};
use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous},
};
use std::fs;
use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

pub async fn init_database() -> Result<SqlitePool, sqlx::Error> {
    let db_path = resolve_db_path("db/db.sqlite");

    if let Some(parent) = Path::new(&db_path).parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    if !Path::new(&db_path).exists() {
        fs::File::create(&db_path)?;
        println!("Database file created at: {}", db_path);
    }

    let connect_options = SqliteConnectOptions::from_str(&format!("sqlite://{}", db_path))?
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        // SQLite has a single writer; extra connections only add lock contention.
        .max_connections(10)
        // Fail fast instead of piling up callers for 30s when the pool is exhausted.
        .acquire_timeout(Duration::from_secs(10))
        .connect_with(connect_options)
        .await?;

    sqlx::migrate!("../../migrations").run(&pool).await?;

    println!("Database connection pool established");
    Ok(pool)
}

pub async fn get_system_metadata(
    key: &str,
    pool: &SqlitePool,
) -> Result<Option<String>, sqlx::Error> {
    let result = sqlx::query_scalar("SELECT value FROM system_metadata WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await?;

    Ok(result)
}

pub async fn set_system_metadata(
    key: &str,
    value: &str,
    pool: &SqlitePool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT OR REPLACE INTO system_metadata (key, value, updated_at) 
        VALUES (?, ?, datetime('now'))
        "#,
    )
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_last_recovery_timestamp(pool: &SqlitePool) -> Result<Option<String>, sqlx::Error> {
    get_system_metadata("last_recovery_timestamp", pool).await
}

pub async fn set_last_recovery_timestamp(
    recovered_until: DateTime<Utc>,
    pool: &SqlitePool,
) -> Result<(), sqlx::Error> {
    set_system_metadata(
        "last_recovery_timestamp",
        &recovered_until.to_rfc3339(),
        pool,
    )
    .await
}
