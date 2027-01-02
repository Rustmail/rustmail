use crate::prelude::i18n::*;
use serenity::all::{ButtonStyle, ReactionType};

mod look;
mod send;

#[cfg(test)]
mod tests;

pub use send::*;

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the remaining ones are sent from #654 on")
)]
#[derive(Debug, Clone)]
pub enum Notice {
    Confirmation {
        headline: Text,
        details: Vec<Text>,
    },
    Information {
        headline: Text,
        details: Vec<Text>,
        list: Vec<Text>,
        buttons: Vec<NoticeButton>,
    },
    Warning {
        headline: Text,
        details: Vec<Text>,
        buttons: Vec<NoticeButton>,
    },
    UsageError {
        headline: Text,
        expected: Text,
        usage: String,
        example: String,
    },
    Refusal {
        headline: Text,
        details: Vec<Text>,
    },
    UnexpectedError {
        headline: Text,
        details: Vec<Text>,
        reference_code: String,
    },
}

#[derive(Debug, Clone)]
pub struct NoticeButton {
    pub custom_id: String,
    pub label: Text,
    pub emoji: Option<ReactionType>,
    pub style: ButtonStyle,
}
