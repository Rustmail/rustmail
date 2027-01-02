use super::with_its_causes;
use crate::prelude::commands::*;
use crate::prelude::i18n::*;
use serenity::Error as SerenityError;
use serenity::all::{ChannelId, RoleId};
use sqlx::Error as SqlxError;
use std::error;
use std::fmt;
use std::io;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum ModmailError {
    Database(DatabaseError),

    Discord(DiscordError),

    Command(CommandError),

    Thread(ThreadError),

    Message(MessageError),

    Config(ConfigError),

    Permission(PermissionError),

    Generic(String),
}

#[derive(Debug, Clone)]
pub enum DatabaseError {
    ConnectionFailed,
    QueryFailed(String),
    NotFound(String),
}

#[derive(Debug, Clone)]
pub enum DiscordError {
    ApiError(String),
    InvalidUserId(String),
    UserNotFound,
    UserIsABot,
    CategoryFull,
    ShardManagerNotFound,
}

#[derive(Debug, Clone)]
pub enum CommandError {
    WrongUsage(UsageError),
    InvalidFormat,
    MissingArguments,
    InvalidArguments(String),
    UnknownCommand(String),
    UnderMaintenance,
    UserAlreadyHasATicket {
        username: String,
        channel: ChannelId,
    },
    ClosureAlreadyScheduled {
        closes_in: Duration,
    },
    NoScheduledClosure,
    SendDmFailed,
    AlertDoesNotExist,
    AlertAlreadySet,
    TimeSkippedByClockChange,
    TicketAlreadyTaken,
    TicketAlreadyReleased,
    SnippetNotFound(String),
    SnippetAlreadyExists(String),
    InvalidSnippetKeyFormat,
    SnippetContentTooLong,
    StatusIsMissing,
    InvalidStatusValue,
    MaintenanceModeNotAllowed,
    ReminderAlreadySubscribed(String),
    ReminderAlreadyUnsubscribed(String),
    ReminderRoleRequired(String),
    ReminderRoleNotFound(String),
    ReminderNotFound(i64),
    ReminderAlreadyCompleted(i64),
    Usage {
        key: &'static str,
    },
    TicketCategoryNotFound(String),
    TicketCategoryAlreadyExists(String),
    TooManyEnabledTicketCategories {
        max: usize,
    },
    InvalidDiscordCategory,
    StaffRoleIsEveryone {
        removing: bool,
    },
    StaffRoleHasNoMembers(RoleId),
    StaffRoleTooLarge {
        role: RoleId,
        count: usize,
        max: usize,
    },
}

#[derive(Debug, Clone)]
pub enum ThreadError {
    UserNotInTheServer(String),
    UserStillInServer,
    NotAThreadChannel,
    NotInTheInboxCategory,
    NotALeftoverChannel,
    ActionInProgress,
    DiscordCategoryNotFound(String),
}

#[derive(Debug, Clone)]
pub enum MessageError {
    MessageNotFound(String),
    NoStaffReplyNumbered(i64),
    NotAStaffReply,
    MessageEmpty,
    EditFailed(String),
    DmAccessFailed(String),
}

#[derive(Debug, Clone)]
pub enum ConfigError {
    FileNotFound,
    ParseError(String),
}

#[derive(Debug, Clone)]
pub enum PermissionError {
    NotStaff,
    NotTheAuthorOfTheReply,
}

impl fmt::Display for ModmailError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ModmailError::Database(err) => write!(f, "Database error: {}", err),
            ModmailError::Discord(err) => write!(f, "Discord error: {}", err),
            ModmailError::Command(err) => write!(f, "Command error: {}", err),
            ModmailError::Thread(err) => write!(f, "Ticket error: {}", err),
            ModmailError::Message(err) => write!(f, "Message error: {}", err),
            ModmailError::Config(err) => write!(f, "Config error: {}", err),
            ModmailError::Permission(err) => write!(f, "Permission error: {}", err),
            ModmailError::Generic(msg) => write!(f, "{}", msg),
        }
    }
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DatabaseError::ConnectionFailed => write!(f, "Failed to connect to database"),
            DatabaseError::QueryFailed(query) => write!(f, "Query failed: {}", query),
            DatabaseError::NotFound(item) => write!(f, "Not found: {}", item),
        }
    }
}

impl fmt::Display for DiscordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DiscordError::ApiError(msg) => write!(f, "Discord API error: {}", msg),
            DiscordError::InvalidUserId(typed) => write!(f, "Not a user ID: {}", typed),
            DiscordError::UserNotFound => write!(f, "User not found"),
            DiscordError::UserIsABot => write!(f, "User is a bot"),
            DiscordError::CategoryFull => write!(f, "Discord category has too many channels"),
            DiscordError::ShardManagerNotFound => write!(f, "Shard manager not found"),
        }
    }
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandError::InvalidFormat => write!(f, "Invalid command format"),
            CommandError::MissingArguments => write!(f, "Missing arguments"),
            CommandError::InvalidArguments(arg) => write!(f, "Invalid arguments: {}", arg),
            CommandError::UnknownCommand(cmd) => write!(f, "Unknown command: {}", cmd),
            CommandError::UnderMaintenance => write!(f, "The bot is under maintenance"),
            CommandError::UserAlreadyHasATicket { username, channel } => {
                write!(f, "{} already has an open ticket: {}", username, channel)
            }
            CommandError::ClosureAlreadyScheduled { closes_in } => {
                let seconds = closes_in.as_secs();
                write!(f, "A closure is already scheduled in {} seconds", seconds)
            }
            CommandError::NoScheduledClosure => write!(f, "No scheduled closure to cancel"),
            CommandError::SendDmFailed => write!(f, "Failed to send DM to user"),
            CommandError::AlertDoesNotExist => write!(f, "Alert does not exist"),
            CommandError::AlertAlreadySet => write!(f, "Alert already set"),
            CommandError::TimeSkippedByClockChange => {
                write!(f, "The time of the reminder is skipped by a clock change")
            }
            CommandError::TicketAlreadyTaken => write!(f, "Ticket already taken"),
            CommandError::Usage { key } => write!(f, "Usage: {}", key),
            CommandError::WrongUsage(error) => {
                write!(f, "{}", error.headline.in_language(Language::English))
            }
            CommandError::TicketCategoryNotFound(name) => {
                write!(f, "Ticket category not found: {}", name)
            }
            CommandError::TicketCategoryAlreadyExists(name) => {
                write!(f, "Ticket category already exists: {}", name)
            }
            CommandError::TooManyEnabledTicketCategories { max } => {
                write!(f, "Too many ticket categories enabled (max {})", max)
            }
            CommandError::InvalidDiscordCategory => write!(f, "Invalid Discord category id"),
            CommandError::StaffRoleIsEveryone { .. } => {
                write!(
                    f,
                    "The @everyone role can't be added to or removed from a ticket"
                )
            }
            CommandError::StaffRoleHasNoMembers(role) => {
                write!(f, "Role {} has no members", role)
            }
            CommandError::StaffRoleTooLarge { role, count, max } => {
                write!(f, "Role {} has {} members, more than {}", role, count, max)
            }
            CommandError::TicketAlreadyReleased => write!(f, "Ticket already released"),
            CommandError::SnippetNotFound(name) => write!(f, "Snippet not found: {}", name),
            CommandError::InvalidSnippetKeyFormat => write!(f, "Invalid snippet key format"),
            CommandError::SnippetContentTooLong => write!(f, "Snippet content is too long"),
            CommandError::SnippetAlreadyExists(name) => {
                write!(f, "Snippet already exists: {}", name)
            }
            CommandError::StatusIsMissing => write!(f, "Status is missing"),
            CommandError::InvalidStatusValue => write!(f, "Invalid status value"),
            CommandError::MaintenanceModeNotAllowed => {
                write!(f, "Only admins can enable maintenance mode")
            }
            CommandError::ReminderAlreadySubscribed(role) => {
                write!(f, "Already subscribed to reminders for role {}", role)
            }
            CommandError::ReminderAlreadyUnsubscribed(role) => {
                write!(f, "Already unsubscribed from reminders for role {}", role)
            }
            CommandError::ReminderRoleRequired(role) => {
                write!(f, "You must have the {} role to perform this action", role)
            }
            CommandError::ReminderRoleNotFound(role) => {
                write!(f, "Role {} not found", role)
            }
            CommandError::ReminderNotFound(reminder_id) => {
                write!(f, "Reminder {} not found", reminder_id)
            }
            CommandError::ReminderAlreadyCompleted(reminder_id) => {
                write!(f, "Reminder {} has already been completed", reminder_id)
            }
        }
    }
}

impl fmt::Display for ThreadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ThreadError::UserNotInTheServer(_) => write!(f, "User has left the server"),
            ThreadError::UserStillInServer => write!(f, "User still in the server"),
            ThreadError::NotAThreadChannel => write!(f, "This channel is not a ticket channel"),
            ThreadError::NotInTheInboxCategory => {
                write!(f, "This channel is not in the inbox category")
            }
            ThreadError::NotALeftoverChannel => {
                write!(
                    f,
                    "This channel is neither a ticket nor in the inbox category"
                )
            }
            ThreadError::ActionInProgress => write!(f, "An action is already in progress"),
            ThreadError::DiscordCategoryNotFound(name) => {
                write!(f, "Discord category not found: {}", name)
            }
        }
    }
}

impl fmt::Display for MessageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MessageError::MessageNotFound(msg) => write!(f, "Message not found: {}", msg),
            MessageError::NoStaffReplyNumbered(number) => {
                write!(f, "No staff reply numbered {}", number)
            }
            MessageError::NotAStaffReply => write!(f, "Not a staff reply"),
            MessageError::MessageEmpty => write!(f, "Message is empty"),
            MessageError::EditFailed(msg) => write!(f, "Failed to edit message: {}", msg),
            MessageError::DmAccessFailed(msg) => write!(f, "Dm access failed: {}", msg),
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::FileNotFound => write!(f, "Configuration file not found"),
            ConfigError::ParseError(msg) => write!(f, "Parse error: {}", msg),
        }
    }
}

impl fmt::Display for PermissionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PermissionError::NotStaff => write!(f, "Only staff can run commands"),
            PermissionError::NotTheAuthorOfTheReply => {
                write!(f, "Only the author of a staff reply can edit it")
            }
        }
    }
}

impl From<SqlxError> for ModmailError {
    fn from(err: SqlxError) -> Self {
        ModmailError::Database(match err {
            SqlxError::RowNotFound => DatabaseError::NotFound("Row".to_string()),
            _ => DatabaseError::QueryFailed(with_its_causes(&err)),
        })
    }
}

impl From<SerenityError> for ModmailError {
    fn from(err: SerenityError) -> Self {
        ModmailError::Discord(DiscordError::ApiError(with_its_causes(&err)))
    }
}

impl From<toml::de::Error> for ModmailError {
    fn from(err: toml::de::Error) -> Self {
        ModmailError::Config(ConfigError::ParseError(err.to_string()))
    }
}

impl From<io::Error> for ModmailError {
    fn from(err: io::Error) -> Self {
        match err.kind() {
            io::ErrorKind::NotFound => ModmailError::Config(ConfigError::FileNotFound),
            _ => ModmailError::Generic(err.to_string()),
        }
    }
}

pub type ModmailResult<T> = Result<T, ModmailError>;

impl error::Error for ModmailError {}
impl error::Error for DatabaseError {}
impl error::Error for DiscordError {}
impl error::Error for CommandError {}
impl error::Error for ThreadError {}
impl error::Error for MessageError {}
impl error::Error for ConfigError {}
impl error::Error for PermissionError {}
