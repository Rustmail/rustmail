use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::utils::*;
use crate::test_support::*;
use serde_json::{Value, json};
use serenity::all::{Attachment, ChannelId, RoleId, UserId};
use std::collections::BTreeSet;
use std::sync::Arc;

const SUBCOMMAND: u64 = 1;
const SUBCOMMAND_GROUP: u64 = 2;

fn on_text() -> Surface {
    Surface::Text {
        prefix: "!".to_string(),
    }
}

fn commands() -> Vec<Arc<dyn DynCommand>> {
    let catalog = every_command().catalog();
    let names = catalog.names();
    names
        .into_iter()
        .map(|name| catalog.find(name).expect("command"))
        .collect()
}

fn usages_on(surface: &Surface) -> Vec<&'static Usage> {
    commands()
        .iter()
        .flat_map(|command| command.usages())
        .map(|described| described.usage)
        .filter(|usage| usage.is_on(surface))
        .collect()
}

fn examples_on(surface: &Surface) -> Vec<String> {
    [Language::English, Language::French]
        .iter()
        .flat_map(|language| {
            usages_on(surface).into_iter().flat_map(|usage| {
                [
                    usage.example_on(surface, *language),
                    usage.example_with_every_argument_on(surface, *language),
                ]
            })
        })
        .collect()
}

struct DiscordClient {
    slash_commands: Vec<Value>,
}

impl DiscordClient {
    async fn with(config: &Config) -> Self {
        let (definitions, _) = every_command().slash_definitions(config).await;
        let slash_commands = json!(definitions)
            .as_array()
            .expect("definitions")
            .iter()
            .filter(|definition| definition["description"].is_string())
            .cloned()
            .collect();
        Self { slash_commands }
    }

    fn fill_in(&self, typed: &str) -> (String, SlashOptions) {
        let typed = typed.strip_prefix('/').expect("slash command");
        let (name, mut rest) = typed.split_once(' ').unwrap_or((typed, ""));
        let mut form = self
            .slash_commands
            .iter()
            .find(|command| command["name"] == name)
            .unwrap_or_else(|| panic!("no slash command in {typed}"));
        let mut path = Vec::new();
        while let Some(subcommand) = options_of(form)
            .iter()
            .find(|option| is_subcommand(option) && option["name"] == first_word(rest))
        {
            path.push(first_word(rest));
            rest = rest[first_word(rest).len()..].trim_start();
            form = subcommand;
        }
        assert!(
            !options_of(form).iter().any(is_subcommand),
            "no subcommand in {typed}"
        );

        let options = options_of(form);
        let mut filled_in: Vec<(&Value, String)> = Vec::new();
        for word in rest.split(' ').filter(|word| !word.is_empty()) {
            let started = options.iter().find_map(|option| {
                let label = format!("{}:", option["name"].as_str()?);
                Some((option, word.strip_prefix(&label)?.to_string()))
            });
            match (started, filled_in.last_mut()) {
                (Some(started), _) => filled_in.push(started),
                (None, Some((_, value))) => value.push_str(&format!(" {word}")),
                (None, None) => panic!("no option for {word} in {typed}"),
            }
        }
        for option in options.iter().filter(|option| is_required(option)) {
            assert!(
                filled_in.iter().any(|(given, _)| given == &option),
                "{} is required in {typed}",
                option["name"]
            );
        }

        let values = SlashOptions::default().with_subcommand(&path);
        let values = filled_in.iter().fold(values, |values, (option, typed)| {
            values.with(option["name"].as_str().expect("name"), value(option, typed))
        });
        (name.to_string(), values)
    }

    fn usages(&self) -> BTreeSet<String> {
        fn add(form: &Value, path: &str, usages: &mut BTreeSet<String>) {
            let path = format!("{path} {}", form["name"].as_str().expect("name"));
            let options = options_of(form);
            if options.iter().any(is_subcommand) {
                options.iter().for_each(|form| add(form, &path, usages));
                return;
            }
            let options = options.iter().map(|option| {
                let name = option["name"].as_str().expect("name");
                if is_required(option) {
                    format!("<{name}>")
                } else {
                    format!("[{name}]")
                }
            });
            usages.insert(in_any_order(&path, options));
        }

        let mut usages = BTreeSet::new();
        for command in &self.slash_commands {
            add(command, "", &mut usages);
        }
        usages
    }
}

fn in_any_order(path: &str, arguments: impl Iterator<Item = String>) -> String {
    let mut arguments: Vec<String> = arguments.collect();
    arguments.sort();
    format!("{} {}", path.trim(), arguments.join(" "))
}

fn first_word(text: &str) -> &str {
    text.split(' ').next().unwrap_or_default()
}

fn options_of(form: &Value) -> &[Value] {
    form["options"].as_array().map_or(&[], Vec::as_slice)
}

fn is_subcommand(option: &Value) -> bool {
    matches!(option["type"].as_u64(), Some(SUBCOMMAND | SUBCOMMAND_GROUP))
}

fn is_required(option: &Value) -> bool {
    option["required"] == true
}

fn value(option: &Value, typed: &str) -> OptionValue {
    let choices = option["choices"].as_array().map_or(&[][..], Vec::as_slice);
    assert!(
        choices.is_empty() || choices.iter().any(|choice| choice["value"] == typed),
        "{typed} is not a choice of {option}"
    );
    match option["type"].as_u64().expect("type") {
        3 => OptionValue::String(typed.to_string()),
        4 => OptionValue::Integer(typed.parse().expect("integer")),
        5 => OptionValue::Boolean(typed.parse().expect("boolean")),
        6 | 9 => OptionValue::User(UserId::new(typed.parse().expect("user ID"))),
        7 => OptionValue::Channel(ChannelId::new(1)),
        8 => OptionValue::Role(RoleId::new(1)),
        10 => OptionValue::Number(typed.parse().expect("number")),
        11 => OptionValue::Attachment(Box::new(attachment(typed))),
        kind => panic!("cannot type an option of type {kind}"),
    }
}

fn attachment(filename: &str) -> Attachment {
    let url = format!("https://cdn.discordapp.com/{filename}");
    serde_json::from_value(json!({
        "id": "1",
        "filename": filename,
        "size": 1,
        "url": url,
        "proxy_url": url,
    }))
    .expect("attachment")
}

fn read_text(typed: &str) -> ModmailResult<ReadyCommand> {
    let (name, args) = split_text_command(typed, "!").expect("text command");
    let command = every_command().text(name);
    command
        .unwrap_or_else(|| panic!("no text command in {typed}"))
        .read_text(args)
}

#[test]
fn every_text_example_is_understood() {
    for example in examples_on(&on_text()) {
        if let Err(error) = read_text(&example) {
            panic!("{example}: {error}");
        }
    }
}

#[tokio::test]
async fn every_slash_example_is_understood() {
    let discord = DiscordClient::with(&single_guild_config(1)).await;

    for example in examples_on(&Surface::Slash) {
        let (name, options) = discord.fill_in(&example);
        let command = every_command().slash(&name).expect("slash command");
        if let Err(error) = command.read_slash(&options) {
            panic!("{example}: {error}");
        }
    }
}

#[test]
fn a_command_typed_wrongly_says_what_is_wrong_and_shows_an_example_that_works() {
    for (typed, problem) in [
        ("!addmod", "The argument `target` is missing."),
        ("!addmod lena", "`lena` is not a member or a role."),
        ("!alert check", "`check` was not understood."),
        ("!baninfo", "The argument `query` is missing."),
        ("!category", "The argument `subcommand` is missing."),
        ("!category roles", "The argument `subcommand` is missing."),
        ("!category timeout", "The argument `seconds` is missing."),
        ("!close soon", "`soon` is not a duration."),
        ("!delete", "The argument `message_id` is missing."),
        ("!delmod @lena", "`@lena` is not a member or a role."),
        ("!edit 3", "The argument `message` is missing."),
        ("!logs lena", "`lena` is not a user ID."),
        ("!move", "The argument `category` is missing."),
        ("!new_thread", "The argument `user_id` is missing."),
        ("!new_thread lena", "`lena` is not a user ID."),
        ("!remind", "The argument `time` is missing."),
        ("!remind unsub", "The argument `role` is missing."),
        ("!snippet", "The argument `key` is missing."),
        ("!status busy", "`busy` is not a status."),
        ("!unremind", "The argument `id` is missing."),
        ("!unremind all", "`all` is not a valid number."),
    ] {
        let error = usage_error(read_text(typed).map(|_| "no error"));
        assert_eq!(error.headline.in_language(Language::English), problem);

        let (name, _) = split_text_command(typed, "!").expect("text command");
        let example = error.usage.example_on(&on_text(), Language::English);
        assert!(example.starts_with(&format!("!{name}")), "{example}");
        assert!(read_text(&example).is_ok(), "{example}");
    }
}

#[tokio::test]
async fn slash_usages_show_exactly_the_options_discord_offers() {
    let discord = DiscordClient::with(&single_guild_config(1)).await;

    let described: BTreeSet<String> = usages_on(&Surface::Slash)
        .iter()
        .map(|usage| {
            let usage = usage.on(&Surface::Slash);
            let usage = usage.strip_prefix('/').expect("slash usage");
            let arguments_start = usage.find(['<', '[']).unwrap_or(usage.len());
            let (path, arguments) = usage.split_at(arguments_start);
            in_any_order(path, arguments.split_whitespace().map(str::to_string))
        })
        .collect();

    assert_eq!(described, discord.usages());
}

#[test]
fn a_usage_is_written_the_way_each_surface_wants_it() {
    for (usage, on_slash, on_text) in [
        (
            &CATEGORY_CREATE,
            "/category create <discord_category_id> <name> [description] [emoji]",
            "?category create <discord_category_id> <name> [| description] [| emoji]",
        ),
        (
            &CLOSE,
            "/close [time_before_close] [silent] [cancel]",
            "?close [time_before_close] [--silent] [cancel]",
        ),
        (&CATEGORY_LIST, "/category list", "?category list"),
    ] {
        let prefix = "?".to_string();
        assert_eq!(usage.on(&Surface::Slash), on_slash);
        assert_eq!(usage.on(&Surface::Text { prefix }), on_text);
    }
}

#[test]
fn every_command_has_a_usage_on_each_of_its_surfaces() {
    for command in commands() {
        for (surface, is_offered) in [
            (Surface::Slash, command.surfaces().slash()),
            (on_text(), command.surfaces().text()),
        ] {
            let usages = command.usages();
            let paths: Vec<String> = usages
                .iter()
                .filter(|described| described.usage.is_on(&surface))
                .map(|described| described.usage.on(&surface))
                .collect();
            assert_eq!(!paths.is_empty(), is_offered, "{}", command.name());
            for path in paths {
                let path = path.trim_start_matches(['/', '!']);
                assert_eq!(first_word(path), command.name());
            }
        }
    }
}
