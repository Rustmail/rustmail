use crate::prelude::commands::*;
use crate::prelude::config::*;
use crate::prelude::errors::*;
use crate::prelude::i18n::*;
use crate::prelude::notices::*;
use rand::RngExt;

const REFERENCE_CODE_LENGTH: usize = 5;
const REFERENCE_CODE_CHARACTERS: &[u8] = b"23456789ABCDEFGHJKMNPQRSTUVWXYZ";

enum Explanation {
    UsageError(UsageError),
    Refusal { headline: Text, details: Text },
    Unexpected,
}

pub fn command_error_notice(error: &ModmailError, surface: &Surface, config: &Config) -> Notice {
    error_notice(error, surface, Text::CommandDidNotFinish, config)
}

pub fn interaction_error_notice(error: &ModmailError, config: &Config) -> Notice {
    error_notice(error, &Surface::Slash, Text::RequestDidNotFinish, config)
}

fn error_notice(
    error: &ModmailError,
    surface: &Surface,
    unexpected_headline: Text,
    config: &Config,
) -> Notice {
    match explain(error, surface) {
        Explanation::UsageError(UsageError {
            usage,
            headline,
            expected,
        }) => Notice::UsageError {
            headline,
            expected,
            usage: usage.on(surface),
            example: usage.example_on(surface, config.language.get_default_language()),
        },
        Explanation::Refusal { headline, details } => Notice::Refusal {
            headline,
            details: vec![details],
        },
        Explanation::Unexpected => {
            unexpected_error(error, unexpected_headline, Text::TryAgainOrGiveCode)
        }
    }
}

pub(super) fn unexpected_error(error: &ModmailError, headline: Text, what_to_do: Text) -> Notice {
    let reference_code = new_reference_code();
    eprintln!("[{reference_code}] {error}");
    Notice::UnexpectedError {
        headline,
        details: vec![what_to_do],
        reference_code,
    }
}

fn new_reference_code() -> String {
    let mut rng = rand::rng();
    (0..REFERENCE_CODE_LENGTH)
        .map(|_| {
            let index = rng.random_range(0..REFERENCE_CODE_CHARACTERS.len());
            char::from(REFERENCE_CODE_CHARACTERS[index])
        })
        .collect()
}

fn refusal(headline: Text, details: Text) -> Explanation {
    Explanation::Refusal { headline, details }
}

fn explain(error: &ModmailError, surface: &Surface) -> Explanation {
    match error {
        ModmailError::Command(error) => explain_command_error(error, surface),
        ModmailError::Discord(error) => explain_discord_error(error),
        ModmailError::Thread(error) => explain_ticket_error(error, surface),
        ModmailError::Message(error) => explain_message_error(error),
        ModmailError::Permission(PermissionError::NotStaff) => {
            refusal(Text::CommandIsForStaff, Text::OnlyStaffCanRunCommands)
        }
        ModmailError::Permission(PermissionError::NotTheAuthorOfTheReply) => {
            refusal(Text::NotYourReply, Text::OnlyItsAuthorCanEditIt)
        }
        ModmailError::Database(_) | ModmailError::Config(_) | ModmailError::Generic(_) => {
            Explanation::Unexpected
        }
    }
}

fn explain_discord_error(error: &DiscordError) -> Explanation {
    match error {
        DiscordError::InvalidUserId(typed) => refusal(
            Text::NotAUserId {
                typed: typed.clone(),
            },
            Text::WhereToFindAUserId,
        ),
        DiscordError::UserNotFound => refusal(Text::NoUserWithThisId, Text::CheckTheUserId),
        DiscordError::UserIsABot => refusal(Text::NoTicketWithABot, Text::ChooseAPerson),
        DiscordError::CategoryFull => refusal(
            Text::DiscordCategoryIsFull,
            Text::ChooseAnotherOrFreeUpSpace,
        ),
        DiscordError::ApiError(_) | DiscordError::ShardManagerNotFound => Explanation::Unexpected,
    }
}

fn explain_ticket_error(error: &ThreadError, surface: &Surface) -> Explanation {
    match error {
        ThreadError::UserNotInTheServer(username) => refusal(
            Text::UserLeft {
                username: username.clone(),
            },
            Text::AnswersWillNotArrive,
        ),
        ThreadError::UserStillInServer => refusal(
            Text::UserStillInServer,
            Text::CloseInstead {
                command: surface.command("close"),
            },
        ),
        ThreadError::NotAThreadChannel => refusal(Text::NotAnOpenTicket, Text::RunInAnOpenTicket),
        ThreadError::NotInTheInboxCategory => {
            refusal(Text::NotInInboxCategory, Text::MoveToInboxCategory)
        }
        ThreadError::NotALeftoverChannel => {
            refusal(Text::NotATicket, Text::OnlyLeftoverChannelsAreDeleted)
        }
        ThreadError::ActionInProgress => refusal(Text::ActionInProgress, Text::WaitThenTryAgain),
        ThreadError::DiscordCategoryNotFound(typed) => refusal(
            Text::NoDiscordCategoryMatches {
                typed: typed.clone(),
            },
            Text::CheckTheDiscordCategory,
        ),
    }
}

fn explain_message_error(error: &MessageError) -> Explanation {
    match error {
        MessageError::NoStaffReplyNumbered(number) => refusal(
            Text::NoStaffReplyNumbered { number: *number },
            Text::CheckTheReplyNumber,
        ),
        MessageError::NotAStaffReply => {
            refusal(Text::NotAStaffReply, Text::OnlyStaffRepliesCanBeDeleted)
        }
        MessageError::NoDirectMessage
        | MessageError::MessageNotFound(_)
        | MessageError::EditFailed(_)
        | MessageError::DmAccessFailed(_) => Explanation::Unexpected,
    }
}

fn explain_command_error(error: &CommandError, surface: &Surface) -> Explanation {
    match error {
        CommandError::WrongUsage(error) => Explanation::UsageError(error.clone()),
        CommandError::Unreadable => Explanation::Unexpected,
        CommandError::TimeSkippedByClockChange => {
            refusal(Text::TimeSkippedByClockChange, Text::ChooseAnotherTime)
        }
        CommandError::UnknownCommand(name) => refusal(
            Text::NoCommandNamed { name: name.clone() },
            Text::SeeEveryCommand {
                command: surface.command("help"),
            },
        ),
        CommandError::UnderMaintenance => {
            refusal(Text::UnderMaintenance, Text::OnlyBotAdminsDuringMaintenance)
        }
        CommandError::MaintenanceModeNotAllowed => {
            refusal(Text::OnlyBotAdminsStartMaintenance, Text::AskABotAdmin)
        }
        CommandError::UserAlreadyHasATicket { username, channel } => refusal(
            Text::UserAlreadyHasATicket {
                username: username.clone(),
            },
            Text::ContinueInTicket { channel: *channel },
        ),
        CommandError::ClosureAlreadyScheduled { closes_in } => refusal(
            Text::ClosureAlreadyScheduled {
                closes_in: *closes_in,
            },
            Text::CancelTheClosureFirst {
                command: surface.command_written("close cancel:true", "close cancel"),
            },
        ),
        CommandError::NoScheduledClosure => {
            refusal(Text::NoScheduledClosure, Text::NothingToCancel)
        }
        CommandError::SendDmFailed => refusal(Text::ReplyNotReceived, Text::UserMayRefuseMessages),
        CommandError::AlertDoesNotExist => refusal(Text::NoAlert, Text::NothingToCancel),
        CommandError::AlertAlreadySet => refusal(Text::AlertAlreadySet, Text::AlertWillPing),
        CommandError::TicketAlreadyTaken => refusal(
            Text::TicketAlreadyTaken,
            Text::ReleaseTheTicket {
                command: surface.command("release"),
            },
        ),
        CommandError::TicketAlreadyReleased => refusal(
            Text::TicketNotTaken,
            Text::TakeTheTicket {
                command: surface.command("take"),
            },
        ),
        CommandError::SnippetNotFound(key) => refusal(
            Text::NoSnippetNamed { key: key.clone() },
            Text::SeeEverySnippet {
                command: surface.command("snippet list"),
            },
        ),
        CommandError::SnippetAlreadyExists(key) => refusal(
            Text::SnippetAlreadyExists { key: key.clone() },
            Text::EditItOrChooseAnotherName {
                command: surface.command("snippet edit"),
            },
        ),
        CommandError::ReminderNotFound(number) => refusal(
            Text::NoReminderNumbered { number: *number },
            Text::CheckTheReminderNumber,
        ),
        CommandError::ReminderAlreadyCompleted(number) => refusal(
            Text::ReminderIsOver { number: *number },
            Text::ReminderWasSentOrCancelled,
        ),
        CommandError::ReminderAlreadySubscribed(role) => refusal(
            Text::AlreadyGetsReminders { role: role.clone() },
            Text::StopReminders {
                command: surface.command_written(
                    &format!("reminder_subscription action:unsubscribe role:{role}"),
                    &format!("remind unsubscribe {role}"),
                ),
            },
        ),
        CommandError::ReminderAlreadyUnsubscribed(role) => refusal(
            Text::AlreadyStoppedReminders { role: role.clone() },
            Text::GetReminders {
                command: surface.command_written(
                    &format!("reminder_subscription action:subscribe role:{role}"),
                    &format!("remind subscribe {role}"),
                ),
            },
        ),
        CommandError::ReminderRoleRequired(role) => refusal(
            Text::RoleNotHeld { role: role.clone() },
            Text::OnlyItsMembersGetReminders,
        ),
        CommandError::ReminderRoleNotFound(typed) => refusal(
            Text::NoRoleMatches {
                typed: typed.clone(),
            },
            Text::CheckTheRoleName,
        ),
        CommandError::StaffRoleIsEveryone { removing } => refusal(
            if *removing {
                Text::EveryoneCannotLoseAccess
            } else {
                Text::EveryoneCannotGetAccess
            },
            Text::ChooseAnotherRoleOrAMember,
        ),
        CommandError::StaffRoleHasNoMembers(role) => refusal(
            Text::NobodyHasThisRole { role: *role },
            Text::ChooseAnotherRoleOrAMember,
        ),
        CommandError::StaffRoleTooLarge { role, count, max } => refusal(
            Text::TooManyMembersInRole {
                role: *role,
                count: *count as u64,
                max: *max as u64,
            },
            Text::ChooseASmallerRoleOrMembers,
        ),
        CommandError::TicketCategoryNotFound(name) => refusal(
            Text::NoCategoryNamed { name: name.clone() },
            Text::SeeEveryCategory {
                command: surface.command("category list"),
            },
        ),
        CommandError::TicketCategoryAlreadyExists(name) => refusal(
            Text::CategoryAlreadyExists { name: name.clone() },
            Text::ChooseAnotherName,
        ),
        CommandError::TooManyEnabledTicketCategories { max } => refusal(
            Text::TooManyEnabledCategories { max: *max as u64 },
            Text::DisableACategory {
                command: surface.command("category disable"),
            },
        ),
    }
}
