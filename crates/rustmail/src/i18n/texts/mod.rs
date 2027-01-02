use crate::prelude::i18n::Language;
use chrono::{DateTime, Utc};
use serenity::all::{ChannelId, RoleId};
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

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the remaining ones are sent from #652 on")
)]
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
    RequestDidNotFinish,
    CommandIsForStaff,
    OnlyStaffCanRunCommands,
    NoCommandNamed {
        name: String,
    },
    SeeEveryCommand {
        command: String,
    },
    UnderMaintenance,
    OnlyBotAdminsDuringMaintenance,
    OnlyBotAdminsStartMaintenance,
    AskABotAdmin,
    NotAnOpenTicket,
    RunInAnOpenTicket,
    NotATicket,
    OnlyLeftoverChannelsAreDeleted,
    NotInInboxCategory,
    MoveToInboxCategory,
    ActionInProgress,
    WaitThenTryAgain,
    NotAUserId {
        typed: String,
    },
    WhereToFindAUserId,
    NoUserWithThisId,
    CheckTheUserId,
    NoTicketWithABot,
    ChooseAPerson,
    UserAlreadyHasATicket {
        username: String,
    },
    ContinueInTicket {
        channel: ChannelId,
    },
    UserStillInServer,
    CloseInstead {
        command: String,
    },
    ClosureAlreadyScheduled {
        closes_in: Duration,
    },
    CancelTheClosureFirst {
        command: String,
    },
    NoScheduledClosure,
    NothingToCancel,
    TicketAlreadyTaken,
    ReleaseTheTicket {
        command: String,
    },
    TicketNotTaken,
    TakeTheTicket {
        command: String,
    },
    ReplyNotReceived,
    UserMayRefuseMessages,
    NoStaffReplyNumbered {
        number: i64,
    },
    CheckTheReplyNumber,
    NotAStaffReply,
    OnlyStaffRepliesCanBeDeleted,
    NotYourReply,
    OnlyItsAuthorCanEditIt,
    NoAlert,
    AlertAlreadySet,
    AlertWillPing,
    SnippetAlreadyExists {
        key: String,
    },
    EditItOrChooseAnotherName {
        command: String,
    },
    NoReminderNumbered {
        number: i64,
    },
    CheckTheReminderNumber,
    ReminderIsOver {
        number: i64,
    },
    ReminderWasSentOrCancelled,
    AlreadyGetsReminders {
        role: String,
    },
    StopReminders {
        command: String,
    },
    AlreadyStoppedReminders {
        role: String,
    },
    GetReminders {
        command: String,
    },
    RoleNotHeld {
        role: String,
    },
    OnlyItsMembersGetReminders,
    NoRoleMatches {
        typed: String,
    },
    CheckTheRoleName,
    EveryoneCannotGetAccess,
    EveryoneCannotLoseAccess,
    NobodyHasThisRole {
        role: RoleId,
    },
    ChooseAnotherRoleOrAMember,
    TooManyMembersInRole {
        role: RoleId,
        count: u64,
        max: u64,
    },
    ChooseASmallerRoleOrMembers,
    NoCategoryNamed {
        name: String,
    },
    SeeEveryCategory {
        command: String,
    },
    CategoryAlreadyExists {
        name: String,
    },
    ChooseAnotherName,
    TooManyEnabledCategories {
        max: u64,
    },
    DisableACategory {
        command: String,
    },
    NoDiscordCategoryMatches {
        typed: String,
    },
    CheckTheDiscordCategory,
    DiscordCategoryIsFull,
    ChooseAnotherOrFreeUpSpace,
    MessageDidNotReachTheTeam,
    OnlyMembersCanOpenATicket,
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
