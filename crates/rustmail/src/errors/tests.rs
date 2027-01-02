use crate::prelude::errors::*;
use crate::test_support::*;
use serde_json::{Value, json};
use serenity::all::HttpBuilder;
use std::net::TcpListener;

const ORANGE: u32 = 0xe67e22;

fn refusal(description: &str) -> Value {
    json!([{ "type": "rich", "color": ORANGE, "description": description }])
}

fn embeds(messages: &[Value]) -> Vec<Value> {
    messages
        .iter()
        .map(|message| message["embeds"].clone())
        .collect()
}

#[tokio::test]
async fn a_user_outside_the_server_is_told_why_their_message_did_not_reach_the_team() {
    let bot = Bot::start().await;
    let stranger = unique_id();

    bot.receive_dm(stranger, "hello").await;

    let dm_channel = bot.discord.dm_channel_with(stranger);
    assert_eq!(
        embeds(&bot.discord.written_messages_in(dm_channel)),
        [refusal(
            "**🚫 Your message did not reach the team.**\nOnly members of the server can open a ticket."
        )]
    );
    assert!(bot.discord.channels_in(bot.inbox).is_empty());
    bot.db.cleanup().await;
}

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
