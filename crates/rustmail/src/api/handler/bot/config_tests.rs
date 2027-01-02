use crate::config::load_config;
use crate::test_support::*;
use axum::http::StatusCode;
use serde_json::{Value, json};

async fn save_from_the_panel(panel: &Panel, edit: impl FnOnce(&mut Value)) -> reqwest::Response {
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
    edit(&mut config);

    client
        .put(&route)
        .header("Cookie", &cookie)
        .json(&config)
        .send()
        .await
        .expect("save the configuration")
}

#[tokio::test]
async fn panel_saves_the_configuration_to_the_file_it_was_loaded_from() {
    let panel = Panel::start().await;

    let response = save_from_the_panel(&panel, |config| {
        config["bot"]["status"] = json!("saved from the panel");
    })
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let saved = load_config(&panel.config_path.display().to_string()).expect("saved file");
    assert_eq!(saved.bot.status, "saved from the panel");
    std::fs::remove_file(&panel.config_path).expect("remove the saved file");
    panel.db.cleanup().await;
}

#[tokio::test]
async fn panel_refuses_a_language_that_is_not_offered() {
    let panel = Panel::start().await;

    let response = save_from_the_panel(&panel, |config| {
        config["language"]["default_language"] = json!("es");
    })
    .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response.text().await.expect("reason"),
        "Language 'es' is not available, use one of: en, fr"
    );
    assert!(!panel.config_path.exists());
    panel.db.cleanup().await;
}
