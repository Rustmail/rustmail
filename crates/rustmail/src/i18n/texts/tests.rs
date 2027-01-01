use super::*;
use chrono::DateTime;

fn in_english_and_french(text: Text) -> [String; 2] {
    [Language::English, Language::French].map(|language| text.in_language(language))
}

fn closes_in(seconds: u64) -> [String; 2] {
    in_english_and_french(Text::TicketWillClose {
        delay: Duration::from_secs(seconds),
    })
}

#[test]
fn a_duration_is_written_out_in_each_language() {
    assert_eq!(
        closes_in(2 * 3600),
        [
            "This ticket will close in 2 hours.",
            "Ce ticket sera fermé dans 2 heures."
        ]
    );
}

#[test]
fn a_duration_keeps_its_two_largest_units() {
    assert_eq!(
        closes_in(86400 + 3600 + 60 + 1),
        [
            "This ticket will close in 1 day and 1 hour.",
            "Ce ticket sera fermé dans 1 jour et 1 heure."
        ]
    );
    assert_eq!(
        closes_in(3 * 86400 + 5 * 60),
        [
            "This ticket will close in 3 days.",
            "Ce ticket sera fermé dans 3 jours."
        ]
    );
    assert_eq!(
        closes_in(90),
        [
            "This ticket will close in 1 minute and 30 seconds.",
            "Ce ticket sera fermé dans 1 minute et 30 secondes."
        ]
    );
}

#[test]
fn no_time_left_takes_the_plural_in_english_and_the_singular_in_french() {
    assert_eq!(
        closes_in(0),
        [
            "This ticket will close in 0 seconds.",
            "Ce ticket sera fermé dans 0 seconde."
        ]
    );
}

#[test]
fn a_count_has_a_singular_and_a_plural_form() {
    let past_tickets = |count| {
        in_english_and_french(Text::PastTickets {
            count,
            username: "lena".to_string(),
        })
    };

    assert_eq!(
        past_tickets(1),
        ["1 past ticket for **lena**", "1 ancien ticket de **lena**"]
    );
    assert_eq!(
        past_tickets(3),
        [
            "3 past tickets for **lena**",
            "3 anciens tickets de **lena**"
        ]
    );
}

#[test]
fn the_verb_follows_the_count() {
    let added = |added| {
        in_english_and_french(Text::RoleMembersAdded {
            added,
            total: 5,
            role: RoleId::new(7),
        })
    };

    assert_eq!(
        added(1),
        [
            "1 of the 5 members of <@&7> now has access to this ticket.",
            "1 des 5 membres de <@&7> a maintenant accès à ce ticket."
        ]
    );
    assert_eq!(
        added(4),
        [
            "4 of the 5 members of <@&7> now have access to this ticket.",
            "4 des 5 membres de <@&7> ont maintenant accès à ce ticket."
        ]
    );
}

#[test]
fn a_date_is_numeric_so_that_discord_adds_no_word_of_its_own() {
    assert_eq!(
        in_english_and_french(Text::PastTicket {
            number: 12,
            opened_at: DateTime::from_timestamp(1_793_715_600, 0).expect("date"),
        }),
        [
            "Ticket 12, opened <t:1793715600:d> <t:1793715600:t>",
            "Ticket 12, ouvert le <t:1793715600:d> <t:1793715600:t>"
        ]
    );
}

#[test]
fn a_name_cannot_change_how_the_text_looks() {
    let [english, _] = in_english_and_french(Text::PastTickets {
        count: 3,
        username: r"**_le\na_**".to_string(),
    });

    assert_eq!(english, r"3 past tickets for **\*\*\_le\\na\_\*\***");
}

#[test]
fn a_typed_value_cannot_end_its_quotation() {
    let [english, french] = in_english_and_french(Text::NotADuration {
        typed: "so`on".to_string(),
    });

    assert_eq!(english, "`so'on` is not a duration.");
    assert_eq!(french, "`so'on` n'est pas une durée.");
}
