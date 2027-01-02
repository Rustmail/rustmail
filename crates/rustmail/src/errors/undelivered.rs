use super::notice::unexpected_error;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::notices::*;

#[derive(Debug)]
pub enum Undelivered {
    UnderMaintenance,
    OutsideTheCommunity,
    Failed(ModmailError),
}

impl From<ModmailError> for Undelivered {
    fn from(error: ModmailError) -> Self {
        Self::Failed(error)
    }
}

impl Undelivered {
    pub fn notice(&self) -> Notice {
        match self {
            Self::UnderMaintenance => Notice::Refusal {
                headline: Text::MessageNotSentDuringMaintenance,
                details: vec![Text::SendItAgainLater],
            },
            Self::OutsideTheCommunity => Notice::Refusal {
                headline: Text::MessageDidNotReachTheTeam,
                details: vec![Text::OnlyMembersCanOpenATicket],
            },
            Self::Failed(error) => unexpected_error(
                error,
                Text::MessageDidNotReachTheTeam,
                Text::SendItAgainOrGiveCode,
            ),
        }
    }
}
