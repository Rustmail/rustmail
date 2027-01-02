use crate::prelude::commands::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use serenity::all::RoleId;

pub const MIN_SELECTION_TIMEOUT_SECONDS: i64 = 30;

static SUBCOMMAND: Argument = Argument::new(
    "subcommand",
    Text::OneOf {
        choices: &[
            "create", "list", "rename", "move", "delete", "enable", "disable", "timeout", "on",
            "off", "roles",
        ],
    },
    "list",
);
static ROLES_SUBCOMMAND: Argument = Argument::new(
    "subcommand",
    Text::OneOf {
        choices: &["add", "remove", "list", "clear"],
    },
    "list",
);
static DISCORD_CATEGORY: Argument =
    Argument::new("discord_category_id", Text::DiscordCategoryId, EXAMPLE_ID);
static NAME: Argument = Argument::in_words("name", Text::CategoryName, Text::ExampleCategory);
static OLD_NAME: Argument =
    Argument::in_words("old_name", Text::CurrentCategoryName, Text::ExampleCategory);
static NEW_NAME: Argument =
    Argument::in_words("new_name", Text::NewCategoryName, Text::ExampleNewCategory);
static DESCRIPTION: Argument = Argument::in_words(
    "description",
    Text::CategoryDescription,
    Text::ExampleCategoryDescription,
)
.after_bar_on_text();
static EMOJI: Argument = Argument::new("emoji", Text::CategoryEmoji, "💳").after_bar_on_text();
static POSITION: Argument = Argument::new("position", Text::CategoryPosition, "2");
static SECONDS: Argument = Argument::new(
    "seconds",
    Text::SecondsAtLeast {
        min: MIN_SELECTION_TIMEOUT_SECONDS,
    },
    "300",
);
static ROLE: Argument = Argument::new("role", Text::RoleIdOrMention, EXAMPLE_ID);

static ANY_CATEGORY: Usage =
    Usage::new("category", &[Required(&SUBCOMMAND)]).only_on(Surfaces::TextOnly);
static ANY_ROLES: Usage = Usage::new(
    "category roles",
    &[Required(&ROLES_SUBCOMMAND), Required(&NAME)],
)
.only_on(Surfaces::TextOnly);
pub static CATEGORY_CREATE: Usage = Usage::new(
    "category create",
    &[
        Required(&DISCORD_CATEGORY),
        Required(&NAME),
        Optional(&DESCRIPTION),
        Optional(&EMOJI),
    ],
);
pub static CATEGORY_LIST: Usage = Usage::new("category list", &[]);
pub static CATEGORY_RENAME: Usage = Usage::new(
    "category rename",
    &[Required(&OLD_NAME), Required(&NEW_NAME)],
);
pub static CATEGORY_MOVE: Usage =
    Usage::new("category move", &[Required(&NAME), Required(&POSITION)]);
pub static CATEGORY_DELETE: Usage = Usage::new("category delete", &[Required(&NAME)]);
pub static CATEGORY_ENABLE: Usage = Usage::new("category enable", &[Required(&NAME)]);
pub static CATEGORY_DISABLE: Usage = Usage::new("category disable", &[Required(&NAME)]);
pub static CATEGORY_TIMEOUT: Usage = Usage::new("category timeout", &[Required(&SECONDS)]);
pub static CATEGORY_ON: Usage = Usage::new("category on", &[]);
pub static CATEGORY_OFF: Usage = Usage::new("category off", &[]);
pub static CATEGORY_ROLES_ADD: Usage =
    Usage::new("category roles add", &[Required(&NAME), Required(&ROLE)]);
pub static CATEGORY_ROLES_REMOVE: Usage =
    Usage::new("category roles remove", &[Required(&NAME), Required(&ROLE)]);
pub static CATEGORY_ROLES_LIST: Usage = Usage::new("category roles list", &[Required(&NAME)]);
pub static CATEGORY_ROLES_CLEAR: Usage = Usage::new("category roles clear", &[Required(&NAME)]);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CategoryArgs {
    Create {
        discord_category_id: u64,
        name: String,
        description: Option<String>,
        emoji: Option<String>,
    },
    List,
    Rename {
        old_name: String,
        new_name: String,
    },
    Move {
        name: String,
        position: i64,
    },
    Delete {
        name: String,
    },
    SetEnabled {
        name: String,
        enabled: bool,
    },
    Timeout {
        seconds: i64,
    },
    Selection {
        enabled: bool,
    },
    Roles(RolesArgs),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RolesArgs {
    Add { name: String, role: RoleId },
    Remove { name: String, role: RoleId },
    List { name: String },
    Clear { name: String },
}

pub fn parse_category_text(args: &str) -> ModmailResult<CategoryArgs> {
    let (subcommand, rest) = split_first(args);
    match subcommand {
        "" => Err(ANY_CATEGORY.missing(&SUBCOMMAND)),
        "create" => {
            let (discord_id, details) = split_first(rest);
            let mut details = details.split('|');
            create(
                discord_id,
                details.next().unwrap_or_default(),
                details.next(),
                details.next(),
            )
        }
        "list" => Ok(CategoryArgs::List),
        "rename" => {
            let (old_name, new_name) = split_first(rest);
            rename(old_name, new_name)
        }
        "move" => {
            let (name, position) = split_last(rest);
            let name = CATEGORY_MOVE.given(name, &NAME)?;
            let typed = CATEGORY_MOVE.given(position, &POSITION)?;
            let position = typed
                .parse()
                .map_err(|_| CATEGORY_MOVE.wrong(&POSITION, Text::NotAValidNumber { typed }))?;
            Ok(CategoryArgs::Move { name, position })
        }
        "delete" | "remove" => delete(rest),
        "enable" => set_enabled(rest, true),
        "disable" => set_enabled(rest, false),
        "timeout" => timeout(&CATEGORY_TIMEOUT.given(rest, &SECONDS)?),
        "on" => Ok(CategoryArgs::Selection { enabled: true }),
        "off" => Ok(CategoryArgs::Selection { enabled: false }),
        "roles" => parse_roles_text(rest).map(CategoryArgs::Roles),
        name => {
            let name = name.to_string();
            Err(ANY_CATEGORY.wrong(&SUBCOMMAND, Text::NoSubcommandNamed { name }))
        }
    }
}

fn parse_roles_text(rest: &str) -> ModmailResult<RolesArgs> {
    let (subcommand, rest) = split_first(rest);
    let name_and_role = |usage: &'static Usage| {
        let (name, role) = split_last(rest);
        let name = usage.given(name, &NAME)?;
        let typed = usage.given(role, &ROLE)?;
        let role =
            parse_role(&typed).ok_or_else(|| usage.wrong(&ROLE, Text::NotARole { typed }))?;
        Ok((name, role))
    };
    match subcommand {
        "" => Err(ANY_ROLES.missing(&ROLES_SUBCOMMAND)),
        "add" => {
            name_and_role(&CATEGORY_ROLES_ADD).map(|(name, role)| RolesArgs::Add { name, role })
        }
        "remove" => name_and_role(&CATEGORY_ROLES_REMOVE)
            .map(|(name, role)| RolesArgs::Remove { name, role }),
        "list" => CATEGORY_ROLES_LIST
            .given(rest, &NAME)
            .map(|name| RolesArgs::List { name }),
        "clear" => CATEGORY_ROLES_CLEAR
            .given(rest, &NAME)
            .map(|name| RolesArgs::Clear { name }),
        name => {
            let name = name.to_string();
            Err(ANY_ROLES.wrong(&ROLES_SUBCOMMAND, Text::NoSubcommandNamed { name }))
        }
    }
}

pub fn parse_category_slash(options: &SlashOptions) -> ModmailResult<CategoryArgs> {
    let string = |name: &str| options.string(name).unwrap_or_default();
    let name = string("name");

    match options.subcommand().as_slice() {
        ["create"] => create(
            string("discord_category_id"),
            name,
            options.string("description"),
            options.string("emoji"),
        ),
        ["list"] => Ok(CategoryArgs::List),
        ["delete"] => delete(name),
        ["rename"] => rename(string("old_name"), string("new_name")),
        ["move"] => Ok(CategoryArgs::Move {
            name: CATEGORY_MOVE.given(name, &NAME)?,
            position: options
                .integer("position")
                .ok_or_else(|| CATEGORY_MOVE.missing(&POSITION))?,
        }),
        ["enable"] => set_enabled(name, true),
        ["disable"] => set_enabled(name, false),
        ["timeout"] => options
            .integer("seconds")
            .ok_or_else(|| CATEGORY_TIMEOUT.missing(&SECONDS))
            .and_then(|seconds| timeout(&seconds.to_string())),
        ["on"] => Ok(CategoryArgs::Selection { enabled: true }),
        ["off"] => Ok(CategoryArgs::Selection { enabled: false }),
        ["roles", subcommand] => {
            parse_roles_slash(subcommand, name, options.role("role")).map(CategoryArgs::Roles)
        }
        _ => Err(unreadable_command()),
    }
}

fn parse_roles_slash(
    subcommand: &str,
    name: &str,
    role: Option<RoleId>,
) -> ModmailResult<RolesArgs> {
    let name = |usage: &'static Usage| usage.given(name, &NAME);
    let role = |usage: &'static Usage| role.ok_or_else(|| usage.missing(&ROLE));
    match subcommand {
        "add" => Ok(RolesArgs::Add {
            name: name(&CATEGORY_ROLES_ADD)?,
            role: role(&CATEGORY_ROLES_ADD)?,
        }),
        "remove" => Ok(RolesArgs::Remove {
            name: name(&CATEGORY_ROLES_REMOVE)?,
            role: role(&CATEGORY_ROLES_REMOVE)?,
        }),
        "list" => name(&CATEGORY_ROLES_LIST).map(|name| RolesArgs::List { name }),
        "clear" => name(&CATEGORY_ROLES_CLEAR).map(|name| RolesArgs::Clear { name }),
        _ => Err(unreadable_command()),
    }
}

fn create(
    discord_id: &str,
    name: &str,
    description: Option<&str>,
    emoji: Option<&str>,
) -> ModmailResult<CategoryArgs> {
    let typed = CATEGORY_CREATE.given(discord_id, &DISCORD_CATEGORY)?;
    let name = CATEGORY_CREATE.given(name, &NAME)?;
    let discord_category_id = typed.parse().map_err(|_| {
        CATEGORY_CREATE.wrong(&DISCORD_CATEGORY, Text::NotADiscordCategoryId { typed })
    })?;
    let optional = |value: Option<&str>| {
        value
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    };
    Ok(CategoryArgs::Create {
        discord_category_id,
        name,
        description: optional(description),
        emoji: optional(emoji),
    })
}

fn rename(old_name: &str, new_name: &str) -> ModmailResult<CategoryArgs> {
    Ok(CategoryArgs::Rename {
        old_name: CATEGORY_RENAME.given(old_name, &OLD_NAME)?,
        new_name: CATEGORY_RENAME.given(new_name, &NEW_NAME)?,
    })
}

fn delete(name: &str) -> ModmailResult<CategoryArgs> {
    let name = CATEGORY_DELETE.given(name, &NAME)?;
    Ok(CategoryArgs::Delete { name })
}

fn set_enabled(name: &str, enabled: bool) -> ModmailResult<CategoryArgs> {
    let usage = if enabled {
        &CATEGORY_ENABLE
    } else {
        &CATEGORY_DISABLE
    };
    let name = usage.given(name, &NAME)?;
    Ok(CategoryArgs::SetEnabled { name, enabled })
}

fn timeout(typed: &str) -> ModmailResult<CategoryArgs> {
    typed
        .parse()
        .ok()
        .filter(|&seconds| seconds >= MIN_SELECTION_TIMEOUT_SECONDS)
        .map(|seconds| CategoryArgs::Timeout { seconds })
        .ok_or_else(|| {
            let typed = typed.to_string();
            CATEGORY_TIMEOUT.wrong(&SECONDS, Text::NotAValidNumber { typed })
        })
}

fn parse_role(raw: &str) -> Option<RoleId> {
    let raw = raw.trim();
    raw.strip_prefix("<@&")
        .and_then(|mention| mention.strip_suffix('>'))
        .unwrap_or(raw)
        .parse::<u64>()
        .ok()
        .filter(|&id| id != 0)
        .map(RoleId::new)
}

fn split_first(text: &str) -> (&str, &str) {
    let text = text.trim();
    let (first, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    (first, rest.trim())
}

fn split_last(text: &str) -> (&str, &str) {
    text.rsplit_once(char::is_whitespace).unwrap_or((text, ""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::*;

    #[test]
    fn text_create_with_optional_parts() {
        assert_eq!(
            parse_category_text("create 42 Billing | Payment issues | 💳").unwrap(),
            CategoryArgs::Create {
                discord_category_id: 42,
                name: "Billing".into(),
                description: Some("Payment issues".into()),
                emoji: Some("💳".into()),
            }
        );
        assert_eq!(
            parse_category_text("create 42 Billing").unwrap(),
            CategoryArgs::Create {
                discord_category_id: 42,
                name: "Billing".into(),
                description: None,
                emoji: None,
            }
        );
    }

    #[test]
    fn the_complete_example_of_create_gives_every_part_of_a_category() {
        let prefix = "!".to_string();
        let example = CATEGORY_CREATE
            .example_with_every_argument_on(&Surface::Text { prefix }, Language::English);
        let typed = example.strip_prefix("!category ").unwrap();

        assert_eq!(
            parse_category_text(typed).unwrap(),
            CategoryArgs::Create {
                discord_category_id: 123456789012345678,
                name: "Billing".into(),
                description: Some("Invoices and refunds".into()),
                emoji: Some("💳".into()),
            }
        );
    }

    #[test]
    fn text_create_errors() {
        for (typed, problem) in [
            ("create", "The argument `discord_category_id` is missing."),
            ("create 42", "The argument `name` is missing."),
            (
                "create 42 | Payment issues",
                "The argument `name` is missing.",
            ),
            (
                "create abc Billing",
                "`abc` is not the ID of a Discord category.",
            ),
        ] {
            assert_eq!(told(parse_category_text(typed)), problem);
        }
    }

    #[test]
    fn text_move_accepts_names_with_spaces() {
        assert_eq!(
            parse_category_text("move Billing support 2").unwrap(),
            CategoryArgs::Move {
                name: "Billing support".into(),
                position: 2,
            }
        );
    }

    #[test]
    fn text_move_errors() {
        for (typed, problem) in [
            ("move", "The argument `name` is missing."),
            ("move Billing", "The argument `position` is missing."),
            ("move Billing first", "`first` is not a valid number."),
        ] {
            assert_eq!(told(parse_category_text(typed)), problem);
        }
    }

    #[test]
    fn text_toggles_and_timeout() {
        assert_eq!(
            parse_category_text("disable Billing").unwrap(),
            CategoryArgs::SetEnabled {
                name: "Billing".into(),
                enabled: false,
            }
        );
        assert_eq!(
            parse_category_text("off").unwrap(),
            CategoryArgs::Selection { enabled: false }
        );
        assert_eq!(
            parse_category_text("timeout 60").unwrap(),
            CategoryArgs::Timeout { seconds: 60 }
        );
    }

    #[test]
    fn a_timeout_has_a_lower_limit() {
        let too_short = || parse_category_text("timeout 10");

        assert_eq!(told(too_short()), "`10` is not a valid number.");
        assert_eq!(
            usage_error(too_short())
                .expected
                .in_language(Language::English),
            "a number of seconds, 30 or more"
        );
    }

    #[test]
    fn text_roles() {
        assert_eq!(
            parse_category_text("roles add Billing support <@&7>").unwrap(),
            CategoryArgs::Roles(RolesArgs::Add {
                name: "Billing support".into(),
                role: RoleId::new(7),
            })
        );
        assert_eq!(
            parse_category_text("roles clear Billing").unwrap(),
            CategoryArgs::Roles(RolesArgs::Clear {
                name: "Billing".into()
            })
        );
    }

    #[test]
    fn text_roles_errors() {
        for (typed, problem) in [
            ("roles", "The argument `subcommand` is missing."),
            ("roles nope", "There is no subcommand named `nope`."),
            ("roles add", "The argument `name` is missing."),
            ("roles add Billing", "The argument `role` is missing."),
            ("roles remove Billing support", "`support` is not a role."),
            ("roles clear", "The argument `name` is missing."),
        ] {
            assert_eq!(told(parse_category_text(typed)), problem);
        }
    }

    #[test]
    fn text_without_a_known_subcommand() {
        assert_eq!(
            told(parse_category_text("")),
            "The argument `subcommand` is missing."
        );
        assert_eq!(
            told(parse_category_text("explode")),
            "There is no subcommand named `explode`."
        );
    }

    #[test]
    fn slash_subcommands() {
        let rename = SlashOptions::default()
            .with_subcommand(&["rename"])
            .with("old_name", OptionValue::String("A".into()))
            .with("new_name", OptionValue::String(" B ".into()));
        assert_eq!(
            parse_category_slash(&rename).unwrap(),
            CategoryArgs::Rename {
                old_name: "A".into(),
                new_name: "B".into(),
            }
        );

        let roles = SlashOptions::default()
            .with_subcommand(&["roles", "remove"])
            .with("name", OptionValue::String("A".into()))
            .with("role", OptionValue::Role(RoleId::new(3)));
        assert_eq!(
            parse_category_slash(&roles).unwrap(),
            CategoryArgs::Roles(RolesArgs::Remove {
                name: "A".into(),
                role: RoleId::new(3),
            })
        );

        let timeout = SlashOptions::default()
            .with_subcommand(&["timeout"])
            .with("seconds", OptionValue::Integer(5));
        assert_eq!(
            told(parse_category_slash(&timeout)),
            "`5` is not a valid number."
        );
    }
}
