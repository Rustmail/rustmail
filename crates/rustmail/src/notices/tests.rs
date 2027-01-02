use super::*;
use chrono::DateTime;
use serde_json::{Value, json};
use serenity::all::RoleId;
use std::time::Duration;

const GREY: u32 = 0x99aab5;
const YELLOW: u32 = 0xf0b232;
const ORANGE: u32 = 0xe67e22;
const RED: u32 = 0xed4245;

fn sent(notice: &Notice, language: Language) -> Value {
    let message = serde_json::to_value(notice.to_message(language)).expect("message");
    json!({
        "content": message["content"],
        "embeds": message["embeds"],
        "components": message["components"],
    })
}

fn assert_look(notice: Notice, english: Value, french: Value) {
    assert_eq!(sent(&notice, Language::English), english);
    assert_eq!(sent(&notice, Language::French), french);
}

fn line(content: &str) -> Value {
    json!({ "content": content, "embeds": [], "components": null })
}

fn embed(colour: u32, description: &str) -> Value {
    json!({
        "content": null,
        "embeds": [{ "type": "rich", "color": colour, "description": description }],
        "components": null,
    })
}

fn button(custom_id: &str, style: u8, label: &str) -> Value {
    json!({
        "type": 2,
        "style": style,
        "custom_id": custom_id,
        "label": label,
        "disabled": false,
    })
}

fn with_buttons(mut look: Value, buttons: Value) -> Value {
    look["components"] = json!([{ "type": 1, "components": buttons }]);
    look
}

fn lena() -> String {
    "lena.k".to_string()
}

#[test]
fn a_confirmation_is_a_plain_line_with_its_details_in_small_text() {
    assert_look(
        Notice::Confirmation {
            headline: Text::TicketWillClose {
                delay: Duration::from_secs(2 * 3600),
            },
            details: vec![Text::ReplacesClosure {
                planned_in: Duration::from_secs(45 * 60),
            }],
        },
        line("This ticket will close in 2 hours.\n-# Replaces the closure planned in 45 minutes."),
        line(
            "Ce ticket sera fermé dans 2 heures.\n-# Remplace la fermeture prévue dans 45 minutes.",
        ),
    );
}

#[test]
fn a_short_information_is_a_plain_line() {
    assert_look(
        Notice::Information {
            headline: Text::PastTickets {
                count: 3,
                username: lena(),
            },
            details: Vec::new(),
            list: Vec::new(),
            buttons: Vec::new(),
        },
        line("3 past tickets for **lena.k**"),
        line("3 anciens tickets de **lena.k**"),
    );
}

#[test]
fn a_long_information_is_a_grey_embed_without_icon() {
    let past_ticket = |number, opened_at| Text::PastTicket {
        number,
        opened_at: DateTime::from_timestamp(opened_at, 0).expect("date"),
    };

    assert_look(
        Notice::Information {
            headline: Text::PastTickets {
                count: 2,
                username: lena(),
            },
            details: Vec::new(),
            list: vec![
                past_ticket(12, 1_793_715_600),
                past_ticket(9, 1_787_130_000),
            ],
            buttons: Vec::new(),
        },
        embed(
            GREY,
            "**2 past tickets for lena.k**\n\
             Ticket 12, opened <t:1793715600:d> <t:1793715600:t>\n\
             Ticket 9, opened <t:1787130000:d> <t:1787130000:t>",
        ),
        embed(
            GREY,
            "**2 anciens tickets de lena.k**\n\
             Ticket 12, ouvert le <t:1793715600:d> <t:1793715600:t>\n\
             Ticket 9, ouvert le <t:1787130000:d> <t:1787130000:t>",
        ),
    );
}

#[test]
fn an_information_with_buttons_is_a_grey_embed_with_translated_labels() {
    let with_button = |description, label| {
        with_buttons(
            embed(GREY, description),
            json!([button("logs:next", 1, label)]),
        )
    };

    assert_look(
        Notice::Information {
            headline: Text::PastTickets {
                count: 3,
                username: lena(),
            },
            details: Vec::new(),
            list: Vec::new(),
            buttons: vec![NoticeButton {
                custom_id: "logs:next".to_string(),
                label: Text::NextPage,
                emoji: None,
                style: ButtonStyle::Primary,
            }],
        },
        with_button("**3 past tickets for lena.k**", "Next page"),
        with_button("**3 anciens tickets de lena.k**", "Page suivante"),
    );
}

#[test]
fn a_name_with_markup_does_not_break_the_bold_first_sentence() {
    let headline_for = |username: &str| {
        let notice = Notice::Information {
            headline: Text::PastTickets {
                count: 3,
                username: username.to_string(),
            },
            details: Vec::new(),
            list: vec![Text::NextPage],
            buttons: Vec::new(),
        };
        let look = sent(&notice, Language::English);
        let description = look["embeds"][0]["description"].as_str().expect("text");
        description.lines().next().expect("headline").to_string()
    };

    assert_eq!(headline_for("a`b"), r"**3 past tickets for a\`b**");
    assert_eq!(headline_for("a**b"), r"**3 past tickets for a\*\*b**");
    assert_eq!(
        headline_for("[a](https://b.c)"),
        r"**3 past tickets for \[a](https://b.c)**"
    );
}

#[test]
fn a_warning_is_a_yellow_embed() {
    assert_look(
        Notice::Warning {
            headline: Text::RoleMembersAdded {
                added: 4,
                total: 5,
                role: RoleId::new(7),
            },
            details: vec![Text::MembersNotAdded { count: 1 }],
            buttons: Vec::new(),
        },
        embed(
            YELLOW,
            "**⚠️ 4 of the 5 members of <@&7> now have access to this ticket.**\n\
             1 member could not be added. Try again with their name.",
        ),
        embed(
            YELLOW,
            "**⚠️ 4 des 5 membres de <@&7> ont maintenant accès à ce ticket.**\n\
             1 membre n'a pas pu être ajouté. Réessayez avec son nom.",
        ),
    );
}

#[test]
fn a_warning_can_ask_what_to_do_with_buttons() {
    let with_choice = |description, keep_open, close| {
        with_buttons(
            embed(YELLOW, description),
            json!([
                button("ticket:keep", 3, keep_open),
                button("ticket:delete", 4, close)
            ]),
        )
    };
    let choice = |custom_id: &str, label, style| NoticeButton {
        custom_id: custom_id.to_string(),
        label,
        emoji: None,
        style,
    };

    assert_look(
        Notice::Warning {
            headline: Text::UserLeft { username: lena() },
            details: vec![Text::AnswersWillNotArrive],
            buttons: vec![
                choice("ticket:keep", Text::KeepOpen, ButtonStyle::Success),
                choice("ticket:delete", Text::Close, ButtonStyle::Danger),
            ],
        },
        with_choice(
            "**⚠️ lena.k left the server.**\n\
             You can still read this ticket, but nothing you send will reach them.",
            "Keep open",
            "Close",
        ),
        with_choice(
            "**⚠️ lena.k a quitté le serveur.**\n\
             Vous pouvez encore lire ce ticket, mais vos réponses n'arriveront plus.",
            "Laisser ouvert",
            "Fermer",
        ),
    );
}

#[test]
fn a_usage_error_is_an_orange_embed_that_shows_how_to_write_the_command() {
    assert_look(
        Notice::UsageError {
            headline: Text::NotADuration {
                typed: "**soon**".to_string(),
            },
            expected: Text::DurationFormat,
            usage: "!close [duration]".to_string(),
            example: "!close 2h".to_string(),
        },
        embed(
            ORANGE,
            "**✏️ `**soon**` is not a duration.**\n\
             Expected: a number followed by `s`, `m`, `h` or `d`\n\
             Usage: `!close [duration]`\n\
             Example: `!close 2h`",
        ),
        embed(
            ORANGE,
            "**✏️ `**soon**` n'est pas une durée.**\n\
             Attendu : un nombre suivi de `s`, `m`, `h` ou `d`\n\
             Utilisation : `!close [duration]`\n\
             Exemple : `!close 2h`",
        ),
    );
}

#[test]
fn a_refusal_is_an_orange_embed_that_says_why_and_what_to_do() {
    assert_look(
        Notice::Refusal {
            headline: Text::NoSnippetNamed {
                key: "refnd".to_string(),
            },
            details: vec![Text::SeeEverySnippet {
                command: "!snippet list".to_string(),
            }],
        },
        embed(
            ORANGE,
            "**🚫 There is no snippet named `refnd`.**\n\
             See them all with `!snippet list`.",
        ),
        embed(
            ORANGE,
            "**🚫 Aucun snippet ne s'appelle `refnd`.**\n\
             Pour tous les voir : `!snippet list`.",
        ),
    );
}

#[test]
fn an_unexpected_error_is_a_red_embed_with_its_reference_code_in_the_footer() {
    let with_footer = |description: &str, footer: &str| {
        let mut look = embed(RED, description);
        look["embeds"][0]["footer"] = json!({ "text": footer });
        look
    };

    assert_look(
        Notice::UnexpectedError {
            headline: Text::CommandDidNotFinish,
            details: vec![Text::TryAgainOrGiveCode],
            reference_code: "7KQ2M".to_string(),
        },
        with_footer(
            "**❌ Something went wrong, and the command did not finish.**\n\
             Try again. If it happens again, give this code to the person who runs the bot.",
            "Code 7KQ2M",
        ),
        with_footer(
            "**❌ Un problème est survenu, et la commande n'a pas abouti.**\n\
             Réessayez. Si cela se reproduit, donnez ce code à la personne qui gère le bot.",
            "Code 7KQ2M",
        ),
    );
}
