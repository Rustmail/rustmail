use crate::config::load_config;
use crate::test_support::*;
use axum::http::StatusCode;
use serde_json::{Value, json};

#[tokio::test]
async fn panel_saves_the_configuration_to_the_file_it_was_loaded_from() {
    let panel = Panel::start().await;
    let cookie = panel.sign_in(panel.discord.owner_id).await;
    let route = format!("{}/api/bot/config", panel.url);
    let client = reqwest::Client::new();
    let mut config: Value = client
        .get(&route)
        .header("Cookie", &cookie)
        .send()
        .await
        .expect("read the configuration")
        .json()
        .await
        .expect("configuration");
    config["bot"]["status"] = json!("saved from the panel");

    let response = client
        .put(&route)
        .header("Cookie", &cookie)
        .json(&config)
        .send()
        .await
        .expect("save the configuration");

    assert_eq!(response.status(), StatusCode::OK);
    let saved = load_config(&panel.config_path.display().to_string()).expect("saved file");
    assert_eq!(saved.bot.status, "saved from the panel");
    std::fs::remove_file(&panel.config_path).expect("remove the saved file");
    panel.db.cleanup().await;
}
