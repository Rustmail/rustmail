use super::Text;
use super::markup::{bold, code, numeric_date};
use super::time_units::{TimeUnit, two_largest_units};
use serenity::all::Mentionable;
use std::time::Duration;

pub fn write(text: &Text) -> String {
    match text {
        Text::TicketWillClose { delay } => {
            format!("Ce ticket sera fermé dans {}.", duration(*delay))
        }
        Text::ReplacesClosure { planned_in } => format!(
            "Remplace la fermeture prévue dans {}.",
            duration(*planned_in)
        ),
        Text::PastTickets { count, username } => format!(
            "{} de {}",
            counted(*count, "ancien ticket", "anciens tickets"),
            bold(username)
        ),
        Text::PastTicket { number, opened_at } => {
            format!("Ticket {number}, ouvert le {}", numeric_date(opened_at))
        }
        Text::NextPage => "Page suivante".to_string(),
        Text::RoleMembersAdded { added, total, role } => format!(
            "{added} des {} de {} {} maintenant accès à ce ticket.",
            counted(*total, "membre", "membres"),
            role.mention(),
            plural(*added, "a", "ont")
        ),
        Text::MembersNotAdded { count } => format!(
            "{} {}",
            counted(*count, "membre", "membres"),
            plural(
                *count,
                "n'a pas pu être ajouté. Réessayez avec son nom.",
                "n'ont pas pu être ajoutés. Réessayez avec leurs noms."
            )
        ),
        Text::UserLeft { username } => format!("{} a quitté le serveur.", bold(username)),
        Text::AnswersWillNotArrive => {
            "Vous pouvez encore lire ce ticket, mais vos réponses n'arriveront plus.".to_string()
        }
        Text::KeepOpen => "Laisser ouvert".to_string(),
        Text::Close => "Fermer".to_string(),
        Text::NotADuration { typed } => format!("{} n'est pas une durée.", code(typed)),
        Text::DurationFormat => "un nombre suivi de `s`, `m`, `h` ou `d`".to_string(),
        Text::NoSnippetNamed { key } => format!("Aucun snippet ne s'appelle {}.", code(key)),
        Text::SeeEverySnippet { command } => format!("Pour tous les voir : {}.", code(command)),
        Text::CommandDidNotFinish => {
            "Un problème est survenu, et la commande n'a pas abouti.".to_string()
        }
        Text::TryAgainOrGiveCode => {
            "Réessayez. Si cela se reproduit, donnez ce code à la personne qui gère le bot."
                .to_string()
        }
        Text::Expected { what } => format!("Attendu : {}", write(what)),
        Text::Usage { usage } => format!("Utilisation : {}", code(usage)),
        Text::Example { example } => format!("Exemple : {}", code(example)),
        Text::ReferenceCode { code } => format!("Code {code}"),
    }
}

fn plural<'a>(count: u64, one: &'a str, other: &'a str) -> &'a str {
    if count < 2 { one } else { other }
}

fn counted(count: u64, one: &str, other: &str) -> String {
    format!("{count} {}", plural(count, one, other))
}

fn duration(duration: Duration) -> String {
    two_largest_units(duration)
        .into_iter()
        .map(|(amount, unit)| match unit {
            TimeUnit::Day => counted(amount, "jour", "jours"),
            TimeUnit::Hour => counted(amount, "heure", "heures"),
            TimeUnit::Minute => counted(amount, "minute", "minutes"),
            TimeUnit::Second => counted(amount, "seconde", "secondes"),
        })
        .collect::<Vec<_>>()
        .join(" et ")
}
