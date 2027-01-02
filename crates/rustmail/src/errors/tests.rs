use crate::prelude::errors::*;
use crate::prelude::utils::*;
use crate::test_support::*;
use serde_json::{Value, json};
use serenity::all::{ChannelId, HttpBuilder};
use std::net::TcpListener;
use std::process::Command;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tokio::time::{sleep, timeout};

const ORANGE: u32 = 0xe67e22;
const RED: u32 = 0xed4245;

fn refusal(description: &str) -> Value {
    orange_embed(description)
}

fn usage_error_notice(description: &str) -> Value {
    orange_embed(description)
}

fn orange_embed(description: &str) -> Value {
    json!([{ "type": "rich", "color": ORANGE, "description": description }])
}

fn embeds(messages: &[Value]) -> Vec<Value> {
    messages
        .iter()
        .map(|message| message["embeds"].clone())
        .collect()
}

fn reference_code_of(answer: &Value) -> String {
    let footer = answer["embeds"][0]["footer"]["text"]
        .as_str()
        .expect("footer");
    let code = footer.rsplit(' ').next().expect("reference code");
    assert_eq!(code.len(), 5, "{footer}");
    code.to_string()
}

fn assert_unexpected(answer: &Value, description: &str) {
    let embed = &answer["embeds"][0];
    assert_eq!(embed["color"], json!(RED));
    assert_eq!(embed["description"], json!(description));
    reference_code_of(answer);
}

fn show_snippet(name: &str) -> Value {
    let key = json!({ "name": "key", "type": 3, "value": name });
    json!([{ "name": "show", "type": 1, "options": [key] }])
}

async fn wait_until_empty(bot: &Bot, channel: ChannelId) {
    timeout(Duration::from_secs(5), async {
        while !bot.discord.written_messages_in(channel).is_empty() {
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("the answer is still there");
}

const COMMAND_DID_NOT_FINISH: &str = "**❌ Something went wrong, and the command did not finish.**\nTry again. If it happens again, give this code to the person who runs the bot.";
const REQUEST_DID_NOT_FINISH: &str = "**❌ Something went wrong, and your request did not finish.**\nTry again. If it happens again, give this code to the person who runs the bot.";

const UNDER_MAINTENANCE: &str =
    "**🚫 The bot is under maintenance.**\nOnly bot admins can use it for now. Try again later.";

#[tokio::test]
async fn a_refusal_replies_to_the_text_command() {
    let bot = Bot::start().await;
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));

    let typed = bot
        .receive_text_command(channel, "!snippet show refnd")
        .await;

    let [answer] = &bot.discord.written_messages_in(channel)[..] else {
        panic!("one answer expected");
    };
    assert_eq!(
        answer["embeds"],
        refusal("**🚫 There is no snippet named `refnd`.**\nSee them all with `!snippet list`.")
    );
    assert_eq!(
        answer["message_reference"]["message_id"],
        json!(typed.to_string())
    );
    bot.db.cleanup().await;
}

#[tokio::test]
async fn a_refusal_raised_after_a_public_thinking_is_private() {
    let bot = Bot::start().await;
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));
    let staff = bot.discord.owner_id;

    bot.receive_slash_command(channel, staff, "snippet", show_snippet("refnd"))
        .await;

    assert_eq!(
        embeds(&bot.discord.messages_only_visible_to(staff)),
        [refusal(
            "**🚫 There is no snippet named `refnd`.**\nSee them all with `/snippet list`."
        )]
    );
    assert!(bot.discord.written_messages_in(channel).is_empty());
    assert!(!bot.discord.shows_thinking());
    bot.db.cleanup().await;
}

#[tokio::test]
async fn a_slash_command_typed_wrongly_is_answered_without_a_public_thinking() {
    let bot = Bot::start().await;
    let ticket = bot.open_ticket_with(unique_id()).await;
    let staff = bot.discord.owner_id;

    let soon = json!([{ "name": "time_before_close", "type": 3, "value": "soon" }]);
    bot.receive_slash_command(ticket, staff, "close", soon)
        .await;

    assert_eq!(
        embeds(&bot.discord.messages_only_visible_to(staff)),
        [usage_error_notice(
            "**✏️ `soon` is not a duration.**\n\
             Expected: a number followed by `s`, `m`, `h` or `d`\n\
             Usage: `/close [time_before_close] [silent] [cancel]`\n\
             Example: `/close time_before_close:2h`"
        )]
    );
    assert!(bot.discord.written_messages_in(ticket).is_empty());
    assert!(!bot.discord.ever_showed_public_thinking());
    assert!(!bot.discord.shows_thinking());
    bot.db.cleanup().await;
}

#[tokio::test]
async fn a_usage_error_shows_how_to_write_the_text_command() {
    let bot = Bot::start().await;
    let ticket = bot.open_ticket_with(unique_id()).await;

    bot.receive_text_command(ticket, "!close soon").await;

    assert_eq!(
        embeds(&bot.discord.written_messages_in(ticket)),
        [usage_error_notice(
            "**✏️ `soon` is not a duration.**\n\
             Expected: a number followed by `s`, `m`, `h` or `d`\n\
             Usage: `!close [time_before_close] [--silent] [cancel]`\n\
             Example: `!close 2h`"
        )]
    );
    bot.db.cleanup().await;
}

#[tokio::test]
async fn a_usage_error_follows_the_configured_prefix_and_language() {
    let mut bot = Bot::start().await;
    bot.config.command.prefix = "mm?".to_string();
    bot.config.language.default_language = "fr".to_string();
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));

    bot.receive_text_command(channel, "mm?snippet create refund")
        .await;

    assert_eq!(
        embeds(&bot.discord.written_messages_in(channel)),
        [usage_error_notice(
            "**✏️ Il manque l'argument `content`.**\n\
             Attendu : le texte du snippet, 4000 caractères au plus\n\
             Utilisation : `mm?snippet create <key> <content>`\n\
             Exemple : `mm?snippet create remboursement Votre remboursement est en route.`"
        )]
    );
    bot.db.cleanup().await;
}

#[tokio::test]
async fn a_reply_without_text_or_file_is_a_usage_error_in_a_ticket() {
    let bot = Bot::start().await;
    let ticket = bot.open_ticket_with(unique_id()).await;

    bot.receive_text_command(ticket, "!anonreply").await;

    assert_eq!(
        embeds(&bot.discord.written_messages_in(ticket)),
        [usage_error_notice(
            "**✏️ The argument `message` is missing.**\n\
             Expected: some text, a snippet written as `{{key}}`, or an attached file\n\
             Usage: `!anonreply <message>`\n\
             Example: `!anonreply Your refund is on its way.`"
        )]
    );
    bot.db.cleanup().await;
}

#[tokio::test]
async fn a_refusal_raised_after_a_public_answer_is_private() {
    let bot = Bot::start().await;
    let user_id = bot.discord.add_member(&[]);
    let ticket = bot.open_ticket_with(user_id).await;
    let staff = bot.discord.owner_id;
    bot.discord.refuse_dms_to(user_id);

    let message = json!([{ "name": "message", "type": 3, "value": "hello" }]);
    bot.receive_slash_command(ticket, staff, "reply", message)
        .await;

    assert_eq!(bot.discord.written_messages_in(ticket).len(), 1);
    assert_eq!(
        embeds(&bot.discord.messages_only_visible_to(staff)),
        [refusal(
            "**🚫 The user did not receive your reply.**\nThey may have blocked the bot or turned off their direct messages."
        )]
    );
    bot.db.cleanup().await;
}

#[tokio::test]
async fn an_unexpected_error_raised_after_a_public_thinking_is_private() {
    let bot = Bot::start().await;
    let ticket = bot.open_ticket_with(unique_id()).await;
    let staff = bot.discord.owner_id;
    bot.db.pool.close().await;

    bot.receive_slash_command(ticket, staff, "take", json!([]))
        .await;

    let [answer] = &bot.discord.messages_only_visible_to(staff)[..] else {
        panic!("one private answer expected");
    };
    assert_unexpected(answer, COMMAND_DID_NOT_FINISH);
    assert!(bot.discord.written_messages_in(ticket).is_empty());
    assert!(!bot.discord.shows_thinking());
    bot.db.cleanup().await;
}

#[tokio::test]
async fn the_code_shown_on_discord_finds_the_cause_in_the_terminal() {
    const TEST: &str = "errors::tests::the_code_shown_on_discord_finds_the_cause_in_the_terminal";
    const IN_ITS_OWN_TERMINAL: &str = "RUSTMAIL_TEST_IN_ITS_OWN_TERMINAL";
    const SHOWN: &str = "shown on Discord: ";

    if std::env::var_os(IN_ITS_OWN_TERMINAL).is_some() {
        let bot = Bot::start().await;
        let ticket = bot.open_ticket_with(unique_id()).await;
        bot.db.pool.close().await;
        bot.receive_text_command(ticket, "!take").await;
        let answer = &bot.discord.written_messages_in(ticket)[0];
        assert_unexpected(answer, COMMAND_DID_NOT_FINISH);
        println!("{SHOWN}{}", reference_code_of(answer));
        bot.db.cleanup().await;
        return;
    }

    let run = Command::new(std::env::current_exe().expect("test program"))
        .args(["--exact", TEST, "--nocapture"])
        .env(IN_ITS_OWN_TERMINAL, "1")
        .output()
        .expect("run in its own terminal");
    let printed = String::from_utf8_lossy(&run.stdout);
    let terminal = String::from_utf8_lossy(&run.stderr);
    let code = printed
        .lines()
        .find_map(|line| Some(line.split_once(SHOWN)?.1))
        .expect("reference code");
    assert!(
        terminal
            .lines()
            .any(|line| line.contains(code) && line.contains("closed pool")),
        "{terminal}"
    );
}

#[tokio::test]
async fn someone_outside_the_staff_is_refused_privately() {
    let bot = Bot::start().await;
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));
    let outsider = bot.discord.add_member(&[]);

    bot.receive_slash_command(channel, outsider, "help", json!([]))
        .await;

    assert_eq!(
        embeds(&bot.discord.messages_only_visible_to(outsider)),
        [refusal(
            "**🚫 You do not have access to this command.**\nOnly the staff of this server can use it."
        )]
    );
    assert!(bot.discord.written_messages_in(channel).is_empty());
    bot.db.cleanup().await;
}

#[tokio::test]
async fn a_slash_command_is_refused_privately_during_maintenance() {
    let bot = Bot::start().await;
    let staff = bot.discord.add_staff_member();
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));
    bot.maintenance_mode.store(true, Ordering::Relaxed);

    bot.receive_slash_command(channel, staff, "help", json!([]))
        .await;

    assert_eq!(
        embeds(&bot.discord.messages_only_visible_to(staff)),
        [refusal(UNDER_MAINTENANCE)]
    );
    assert!(bot.discord.written_messages_in(channel).is_empty());
    bot.db.cleanup().await;
}

#[tokio::test]
async fn a_text_command_is_refused_during_maintenance() {
    let bot = Bot::start().await;
    let staff = bot.discord.add_staff_member();
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));
    bot.maintenance_mode.store(true, Ordering::Relaxed);

    bot.receive_text_command_from(staff, channel, "!help").await;

    assert_eq!(
        embeds(&bot.discord.written_messages_in(channel)),
        [refusal(UNDER_MAINTENANCE)]
    );
    bot.db.cleanup().await;
}

#[tokio::test]
async fn an_error_answering_a_text_command_stays_by_default() {
    let mut bot = Bot::start().await;
    bot.config.error_handling.error_message_ttl = Some(0);
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));

    bot.receive_text_command(channel, "!snippet show refnd")
        .await;
    sleep(Duration::from_millis(50)).await;

    assert_eq!(bot.discord.written_messages_in(channel).len(), 1);
    bot.db.cleanup().await;
}

#[tokio::test]
async fn refusals_and_usage_errors_are_deleted_automatically_but_not_unexpected_errors() {
    let mut bot = Bot::start().await;
    bot.config.error_handling.auto_delete_error_messages = true;
    bot.config.error_handling.error_message_ttl = Some(0);
    let ticket = bot.open_ticket_with(unique_id()).await;
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));

    bot.db.pool.close().await;
    bot.receive_text_command(ticket, "!take").await;
    bot.receive_text_command(channel, "!help refnd").await;
    bot.receive_text_command(channel, "!close soon").await;

    wait_until_empty(&bot, channel).await;
    sleep(Duration::from_millis(50)).await;
    assert_unexpected(
        &bot.discord.written_messages_in(ticket)[0],
        COMMAND_DID_NOT_FINISH,
    );
    bot.db.cleanup().await;
}

#[tokio::test]
async fn a_form_filled_in_wrongly_is_refused_privately() {
    let bot = Bot::start().await;
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));
    let staff = bot.discord.owner_id;

    bot.receive_form_in(
        channel,
        staff,
        "thread:create",
        "thread:create:user_id",
        "lena",
    )
    .await;

    assert_eq!(
        embeds(&bot.discord.messages_only_visible_to(staff)),
        [refusal(
            "**🚫 `lena` is not a user ID.**\nA user ID is a long number. Discord lets you copy it once developer mode is on."
        )]
    );
    assert!(bot.discord.written_messages_in(channel).is_empty());
    bot.db.cleanup().await;
}

#[tokio::test]
async fn a_button_clicked_while_another_action_runs_is_refused_privately() {
    let bot = Bot::start().await;
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));
    let staff = bot.discord.owner_id;
    let running_action = get_thread_lock(&bot.config, channel.get());
    let _running = running_action.lock().await;

    bot.receive_click_in(channel, staff, "ticket:delete").await;

    assert_eq!(
        embeds(&bot.discord.messages_only_visible_to(staff)),
        [refusal(
            "**🚫 Another action is already in progress here.**\nWait for it to finish, then try again."
        )]
    );
    bot.db.cleanup().await;
}

#[tokio::test]
async fn an_unexpected_error_after_a_click_is_private() {
    let bot = Bot::start().await;
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));
    let staff = bot.discord.owner_id;

    bot.receive_click_in(channel, staff, "ticket:dont_create")
        .await;

    let [answer] = &bot.discord.messages_only_visible_to(staff)[..] else {
        panic!("one private answer expected");
    };
    assert_unexpected(answer, REQUEST_DID_NOT_FINISH);
    assert!(bot.discord.written_messages_in(channel).is_empty());
    bot.db.cleanup().await;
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
async fn a_scheduled_closure_that_could_not_be_saved_is_not_announced() {
    let bot = Bot::start().await;
    let ticket = bot.open_ticket_with(unique_id()).await;
    sqlx::query(
        "CREATE TRIGGER full_disk BEFORE INSERT ON scheduled_closures
         BEGIN SELECT RAISE(ABORT, 'disk full'); END",
    )
    .execute(&bot.db.pool)
    .await
    .expect("make the database refuse closures");

    bot.receive_text_command(ticket, "!close 2h").await;

    let [answer] = &bot.discord.written_messages_in(ticket)[..] else {
        panic!("one answer expected");
    };
    assert_unexpected(answer, COMMAND_DID_NOT_FINISH);
    bot.db.cleanup().await;
}

#[tokio::test]
async fn a_channel_that_force_close_does_not_handle_is_refused() {
    let bot = Bot::start().await;
    let channel = bot.discord.add_ticket_channel(None);

    bot.receive_text_command(channel, "!force_close").await;

    assert_eq!(
        embeds(&bot.discord.written_messages_in(channel)),
        [refusal(
            "**🚫 This channel is not a ticket.**\nThis command only deletes channels left in the inbox category."
        )]
    );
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
