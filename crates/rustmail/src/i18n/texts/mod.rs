use crate::prelude::i18n::Language;
use chrono::{DateTime, Utc};
use serenity::all::RoleId;
use std::time::Duration;

mod english;
mod french;
mod markup;
mod time_units;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod writing_rules;

pub use markup::bold_sentence;

#[derive(Debug, Clone)]
pub enum Text {
    TicketWillClose {
        delay: Duration,
    },
    ReplacesClosure {
        planned_in: Duration,
    },
    PastTickets {
        count: u64,
        username: String,
    },
    PastTicket {
        number: u64,
        opened_at: DateTime<Utc>,
    },
    NextPage,
    RoleMembersAdded {
        added: u64,
        total: u64,
        role: RoleId,
    },
    MembersNotAdded {
        count: u64,
    },
    UserLeft {
        username: String,
    },
    AnswersWillNotArrive,
    KeepOpen,
    Close,
    NotADuration {
        typed: String,
    },
    DurationFormat,
    NoSnippetNamed {
        key: String,
    },
    SeeEverySnippet {
        command: String,
    },
    CommandDidNotFinish,
    TryAgainOrGiveCode,
    Expected {
        what: Box<Text>,
    },
    Usage {
        usage: String,
    },
    Example {
        example: String,
    },
    ReferenceCode {
        code: String,
    },
}

impl Text {
    pub fn in_language(&self, language: Language) -> String {
        match language {
            Language::English => english::write(self),
            Language::French => french::write(self),
        }
    }
}
