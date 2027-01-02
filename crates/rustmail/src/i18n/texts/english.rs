use super::Text;
use super::markup::{bold, code, numeric_date};
use super::time_units::{TimeUnit, two_largest_units};
use serenity::all::Mentionable;
use std::time::Duration;

pub fn write(text: &Text) -> String {
    match text {
        Text::TicketWillClose { delay } => {
            format!("This ticket will close in {}.", duration(*delay))
        }
        Text::ReplacesClosure { planned_in } => {
            format!("Replaces the closure planned in {}.", duration(*planned_in))
        }
        Text::PastTickets { count, username } => format!(
            "{} for {}",
            counted(*count, "past ticket", "past tickets"),
            bold(username)
        ),
        Text::PastTicket { number, opened_at } => {
            format!("Ticket {number}, opened {}", numeric_date(opened_at))
        }
        Text::NextPage => "Next page".to_string(),
        Text::RoleMembersAdded { added, total, role } => format!(
            "{added} of the {} of {} now {} access to this ticket.",
            counted(*total, "member", "members"),
            role.mention(),
            plural(*added, "has", "have")
        ),
        Text::MembersNotAdded { count } => format!(
            "{} could not be added. Try again with their {}.",
            counted(*count, "member", "members"),
            plural(*count, "name", "names")
        ),
        Text::UserLeft { username } => format!("{} left the server.", bold(username)),
        Text::AnswersWillNotArrive => {
            "You can still read this ticket, but nothing you send will reach them.".to_string()
        }
        Text::KeepOpen => "Keep open".to_string(),
        Text::Close => "Close".to_string(),
        Text::NotADuration { typed } => format!("{} is not a duration.", code(typed)),
        Text::DurationFormat => "a number followed by `s`, `m`, `h` or `d`".to_string(),
        Text::NoSnippetNamed { key } => format!("There is no snippet named {}.", code(key)),
        Text::SeeEverySnippet { command } => format!("See them all with {}.", code(command)),
        Text::CommandDidNotFinish => {
            "Something went wrong, and the command did not finish.".to_string()
        }
        Text::TryAgainOrGiveCode => {
            "Try again. If it happens again, give this code to the person who runs the bot."
                .to_string()
        }
        Text::Expected { what } => format!("Expected: {}", write(what)),
        Text::Usage { usage } => format!("Usage: {}", code(usage)),
        Text::Example { example } => format!("Example: {}", code(example)),
        Text::ReferenceCode { code } => format!("Code {code}"),
    }
}

fn plural<'a>(count: u64, one: &'a str, other: &'a str) -> &'a str {
    if count == 1 { one } else { other }
}

fn counted(count: u64, one: &str, other: &str) -> String {
    format!("{count} {}", plural(count, one, other))
}

fn duration(duration: Duration) -> String {
    two_largest_units(duration)
        .into_iter()
        .map(|(amount, unit)| match unit {
            TimeUnit::Day => counted(amount, "day", "days"),
            TimeUnit::Hour => counted(amount, "hour", "hours"),
            TimeUnit::Minute => counted(amount, "minute", "minutes"),
            TimeUnit::Second => counted(amount, "second", "seconds"),
        })
        .collect::<Vec<_>>()
        .join(" and ")
}
