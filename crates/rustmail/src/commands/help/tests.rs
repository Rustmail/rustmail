use crate::test_support::*;
use serde_json::{Value, json};
use serenity::all::ChannelId;

const DISCORD_MESSAGE_LIMIT: usize = 2000;

fn about(command: &str) -> Value {
    json!([{ "name": "command", "type": 3, "value": command }])
}

async fn text_help(bot: &Bot, channel: ChannelId, typed: &str) -> String {
    bot.receive_text_command(channel, typed).await;
    bot.texts_in(channel).pop().expect("help")
}

async fn slash_help(bot: &Bot, channel: ChannelId, options: Value) -> String {
    let staff = bot.discord.owner_id;
    bot.receive_slash_command(channel, staff, "help", options)
        .await;
    bot.texts_in(channel).pop().expect("help")
}

#[tokio::test]
async fn help_explains_a_command_for_the_surface_it_was_asked_on() {
    let bot = Bot::start().await;
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));

    assert_eq!(
        text_help(&bot, channel, "!help c").await,
        "**close**\n\n\
         Closes this ticket, now or after a delay.\n\
         Usage: `!close [time_before_close] [--silent] [cancel]`\n\
         Example: `!close 2h`\n\n\
         - `time_before_close`: a number followed by `s`, `m`, `h` or `d`\n\
         - `--silent`: close without telling the user\n\
         - `cancel`: cancel the scheduled closure\n\n\
         Shorter: `!c`"
    );
    assert_eq!(
        slash_help(&bot, channel, about("close")).await,
        "**close**\n\n\
         Closes this ticket, now or after a delay.\n\
         Usage: `/close [time_before_close] [silent] [cancel]`\n\
         Example: `/close time_before_close:2h`\n\n\
         - `time_before_close`: a number followed by `s`, `m`, `h` or `d`\n\
         - `silent`: close without telling the user\n\
         - `cancel`: cancel the scheduled closure"
    );
    bot.db.cleanup().await;
}

#[tokio::test]
async fn help_lists_every_form_of_a_command_and_explains_each_argument_once() {
    let bot = Bot::start().await;
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));

    assert_eq!(
        text_help(&bot, channel, "!help snippet").await,
        "**snippet**\n\n\
         - `!snippet create <key> <content>`: Creates a snippet.\n\
         - `!snippet list`: Lists every snippet.\n\
         - `!snippet show <key>`: Shows a snippet.\n\
         - `!snippet edit <key> <content>`: Changes the content of a snippet.\n\
         - `!snippet delete <key>`: Deletes a snippet.\n\
         - `!snippet <key>`: Sends a snippet to the user of this ticket.\n\n\
         Example: `!snippet create refund Your refund is on its way.`\n\n\
         - `key`: the key of the snippet: letters, digits, `-` and `_`\n\
         - `content`: the text of the snippet, up to 4000 characters\n\n\
         Shorter: `!s`"
    );
    bot.db.cleanup().await;
}

#[tokio::test]
async fn help_gives_an_example_for_the_arguments_left_out_of_the_main_one() {
    let bot = Bot::start().await;
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));

    let help = slash_help(&bot, channel, about("remind")).await;

    assert!(help.contains("Example: `/remind time:14:30 content:Call the customer back`"));
    assert!(help.contains("`roles`: the roles to ping, separated by commas, such as `@Support`"));
    bot.db.cleanup().await;
}

#[tokio::test]
async fn help_follows_the_configured_language() {
    let mut bot = Bot::start().await;
    bot.config.language.default_language = "fr".to_string();
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));

    let one_form = slash_help(&bot, channel, about("reply")).await;
    let several_forms = text_help(&bot, channel, "!help snippet").await;

    assert!(one_form.contains("`attachment` : un fichier à envoyer, par exemple `reçu.png`"));
    assert!(several_forms.contains("- `!snippet list` : Liste tous les snippets."));
    bot.db.cleanup().await;
}

#[tokio::test]
async fn help_shows_a_command_missing_from_this_surface_as_written_on_the_other() {
    let bot = Bot::start().await;
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));

    let on_text = text_help(&bot, channel, "!help reminder_subscription").await;
    let on_slash = slash_help(&bot, channel, about("anonreply")).await;

    assert!(on_text.contains("`/reminder_subscription <action> <role>`"));
    assert!(on_slash.contains("`!anonreply <message>`"));
    assert!(on_slash.contains("`!ar`"));
    bot.db.cleanup().await;
}

#[tokio::test]
async fn the_list_of_commands_follows_the_configured_prefix() {
    let mut bot = Bot::start().await;
    bot.config.command.prefix = "?".to_string();
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));

    let list = text_help(&bot, channel, "?help").await;

    assert!(list.contains("use `?help close`"), "{list}");
    assert!(list.contains("- **close**\n"));
    assert!(list.contains("- **help**\n"));
    bot.db.cleanup().await;
}

#[tokio::test]
async fn every_help_fits_in_a_discord_message() {
    let mut bot = Bot::start().await;
    let channel = bot.discord.add_ticket_channel(Some(bot.inbox));

    for language in ["en", "fr"] {
        bot.config.language.default_language = language.to_string();
        for command in every_command().catalog().names() {
            let helps = [
                text_help(&bot, channel, &format!("!help {command}")).await,
                slash_help(&bot, channel, about(command)).await,
            ];
            for help in helps {
                let length = help.chars().count();
                assert!(
                    length <= DISCORD_MESSAGE_LIMIT,
                    "{command} ({language}): {length}"
                );
            }
        }
    }
    bot.db.cleanup().await;
}
