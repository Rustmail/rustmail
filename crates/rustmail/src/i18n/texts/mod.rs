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
    expect(dead_code, reason = "the remaining ones are sent from #654 on")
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
    CloseSilently,
    CancelTheClosure,
    MissingArgument {
        name: String,
    },
    OnlyOneDuration,
    NotATime {
        typed: String,
    },
    NotAValidNumber {
        typed: String,
    },
    NumberTooLow {
        typed: String,
    },
    NotAMemberOrRole {
        typed: String,
    },
    NotARole {
        typed: String,
    },
    NotADiscordCategoryId {
        typed: String,
    },
    NotAStatus {
        typed: String,
    },
    NotASnippetKey {
        typed: String,
    },
    SnippetContentTooLong,
    NoSubcommandNamed {
        name: String,
    },
    NotUnderstood {
        typed: String,
    },
    NothingToSend,
    TimeSkippedByClockChange,
    ChooseAnotherTime,
    OneOf {
        choices: &'static [&'static str],
    },
    NothingOr {
        keyword: &'static str,
    },
    CancelTheAlert,
    UserIdOrMention,
    MemberOrRole,
    RoleIdOrMention,
    RoleNameOrMention,
    OneOfYourRoles,
    BannedUser,
    StaffReplyNumber,
    NewReplyContent,
    ReplyContent,
    ReplyFile,
    HideYourName,
    MessageSnippetOrFile,
    TypedReplyContent,
    CommandName,
    TicketLabel,
    TimeOfDay,
    RolesToRemind,
    ReminderContent,
    ReminderNumber,
    SnippetKey,
    SnippetKeyOrOneOf {
        choices: &'static [&'static str],
    },
    SnippetContent {
        max: u64,
    },
    DiscordCategoryName,
    DiscordCategoryId,
    CategoryName,
    CurrentCategoryName,
    NewCategoryName,
    CategoryDescription,
    CategoryEmoji,
    CategoryPosition,
    SecondsAtLeast {
        min: i64,
    },
    ExampleReply,
    ExampleFile,
    ExampleReminder,
    ExampleKeyword,
    ExampleCategory,
    ExampleNewCategory,
    ExampleCategoryDescription,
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
    TheTeamOpenedATicket,
    WriteHereToAnswer,
    WhatIsYourTicketAbout,
    WithoutAChoice {
        delay: Duration,
    },
    GeneralCategory,
    WordsOfTheOwner {
        words: String,
    },
    MessageDidNotReachTheTeam,
    SendItAgainOrGiveCode,
    MessageNotSentDuringMaintenance,
    SendItAgainLater,
    MessageNotSentWithALargeFile {
        max_megabytes: u32,
    },
    SendASmallerFile,
    MessageNotSentWithoutTextOrFile,
    WriteWordsInstead,
    OnlyMembersCanOpenATicket,
    TakesThisTicket,
    ReleasesThisTicket,
    ShowsTheResponseTime,
    ShowsTheVersion,
    ShowsTheUserId,
    RecoversMissedMessages,
    DeletesALeftoverChannel,
    ClosesThisTicket,
    AlertsYou,
    ShowsABannedUser,
    DeletesAStaffReply,
    EditsAStaffReply,
    ExplainsCommands,
    ListsPastTickets,
    MovesThisTicket,
    OpensATicket,
    LabelsThisTicket,
    ChangesTheStatus,
    GivesAccess,
    TakesAccessAway,
    CancelsAReminder,
    TurnsRemindersOnOrOff,
    SetsAReminder,
    TurnsRemindersBackOn,
    TurnsRemindersOff,
    SendsAStaffReply,
    SendsAnAnonymousReply,
    CreatesASnippet,
    ListsSnippets,
    ShowsASnippet,
    EditsASnippet,
    DeletesASnippet,
    SendsASnippet,
    CreatesACategory,
    ListsCategories,
    RenamesACategory,
    ReordersACategory,
    DeletesACategory,
    OffersACategory,
    StopsOfferingACategory,
    LimitsTheChoiceTime,
    AsksForACategory,
    StopsAskingForACategory,
    PingsARoleForACategory,
    StopsPingingARoleForACategory,
    ListsTheRolesOfACategory,
    RemovesTheRolesOfACategory,
    Commands,
    SameNameOnBothSurfaces,
    ExplainOneCommand {
        command: String,
    },
    AlsoWritten {
        command: String,
    },
    Explained {
        written: String,
        meaning: Box<Text>,
    },
    SuchAs {
        expected: Box<Text>,
        example: String,
    },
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
