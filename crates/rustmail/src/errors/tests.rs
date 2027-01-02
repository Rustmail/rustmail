use crate::prelude::errors::*;
use serenity::all::HttpBuilder;
use std::net::TcpListener;

#[tokio::test]
async fn a_network_failure_keeps_its_cause() {
    let closed_port = TcpListener::bind("127.0.0.1:0")
        .expect("free port")
        .local_addr()
        .expect("address");
    let unreachable = HttpBuilder::new("token")
        .proxy(format!("http://{closed_port}"))
        .ratelimiter_disabled(true)
        .build();

    let error = unreachable.get_current_user().await.expect_err("no answer");

    let printed = ModmailError::from(error).to_string();
    assert!(printed.contains("refused"), "{printed}");
}
