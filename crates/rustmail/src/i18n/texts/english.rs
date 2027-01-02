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
        Text::RequestDidNotFinish => {
            "Something went wrong, and your request did not finish.".to_string()
        }
        Text::CommandIsForStaff => "You do not have access to this command.".to_string(),
        Text::OnlyStaffCanRunCommands => "Only the staff of this server can use it.".to_string(),
        Text::NoCommandNamed { name } => {
            format!("There is no command named {}.", code(name))
        }
        Text::SeeEveryCommand { command } => {
            format!("See them all with {}.", code(command))
        }
        Text::UnderMaintenance => "The bot is under maintenance.".to_string(),
        Text::OnlyBotAdminsDuringMaintenance => {
            "Only bot admins can use it for now. Try again later.".to_string()
        }
        Text::OnlyBotAdminsStartMaintenance => {
            "Only bot admins can turn on maintenance mode.".to_string()
        }
        Text::AskABotAdmin => "Ask one of them to do it.".to_string(),
        Text::NotAnOpenTicket => "This channel is not an open ticket.".to_string(),
        Text::RunInAnOpenTicket => "Run this command in the channel of an open ticket.".to_string(),
        Text::NotATicket => "This channel is not a ticket.".to_string(),
        Text::OnlyLeftoverChannelsAreDeleted => {
            "This command only deletes channels left in the inbox category.".to_string()
        }
        Text::NotInInboxCategory => "This channel is not in the inbox category.".to_string(),
        Text::MoveToInboxCategory => "Move it there, then try again.".to_string(),
        Text::ActionInProgress => "Another action is already in progress here.".to_string(),
        Text::WaitThenTryAgain => "Wait for it to finish, then try again.".to_string(),
        Text::NotAUserId { typed } => {
            format!("{} is not a user ID.", code(typed))
        }
        Text::WhereToFindAUserId => {
            "A user ID is a long number. Discord lets you copy it once developer mode is on."
                .to_string()
        }
        Text::NoUserWithThisId => "No Discord user has this ID.".to_string(),
        Text::CheckTheUserId => "Check the ID, then try again.".to_string(),
        Text::NoTicketWithABot => "A ticket cannot be opened with a bot.".to_string(),
        Text::ChooseAPerson => "Choose a person instead.".to_string(),
        Text::UserAlreadyHasATicket { username } => {
            format!("{} already has an open ticket.", bold(username))
        }
        Text::ContinueInTicket { channel } => {
            format!("Continue in {}.", channel.mention())
        }
        Text::UserStillInServer => "The user of this ticket is still in the server.".to_string(),
        Text::CloseInstead { command } => {
            format!("Close the ticket with {} instead.", code(command))
        }
        Text::ClosureAlreadyScheduled { closes_in } => {
            format!(
                "This ticket is already scheduled to close in {}.",
                duration(*closes_in)
            )
        }
        Text::CancelTheClosureFirst { command } => {
            format!(
                "To close it now, first cancel that closure with {}.",
                code(command)
            )
        }
        Text::NoScheduledClosure => "This ticket has no scheduled closure.".to_string(),
        Text::NothingToCancel => "There is nothing to cancel.".to_string(),
        Text::TicketAlreadyTaken => "You have already taken this ticket.".to_string(),
        Text::ReleaseTheTicket { command } => {
            format!("To leave it to someone else, use {}.", code(command))
        }
        Text::TicketNotTaken => "Nobody has taken this ticket.".to_string(),
        Text::TakeTheTicket { command } => {
            format!("To take it, use {}.", code(command))
        }
        Text::ReplyNotReceived => "The user did not receive your reply.".to_string(),
        Text::UserMayRefuseMessages => {
            "They may have blocked the bot or turned off their direct messages.".to_string()
        }
        Text::NoStaffReplyNumbered { number } => {
            format!("This ticket has no staff reply number {number}.")
        }
        Text::CheckTheReplyNumber => {
            "The number is written at the bottom of each staff reply.".to_string()
        }
        Text::NotAStaffReply => "This message is not a staff reply of this ticket.".to_string(),
        Text::OnlyStaffRepliesCanBeDeleted => {
            "Only staff replies can be deleted with the bot.".to_string()
        }
        Text::NotYourReply => "You did not write this reply.".to_string(),
        Text::OnlyItsAuthorCanEditIt => "Only its author can edit it.".to_string(),
        Text::NoAlert => "You have no alert on this ticket.".to_string(),
        Text::AlertAlreadySet => "You already have an alert on this ticket.".to_string(),
        Text::AlertWillPing => "You will be pinged the next time the user writes.".to_string(),
        Text::SnippetAlreadyExists { key } => {
            format!("There is already a snippet named {}.", code(key))
        }
        Text::EditItOrChooseAnotherName { command } => {
            format!("Change it with {}, or choose another name.", code(command))
        }
        Text::NoReminderNumbered { number } => {
            format!("There is no reminder number {number}.")
        }
        Text::CheckTheReminderNumber => {
            "The number is written at the bottom of the message that confirmed the reminder."
                .to_string()
        }
        Text::ReminderIsOver { number } => {
            format!("Reminder number {number} is already over.")
        }
        Text::ReminderWasSentOrCancelled => {
            "It was sent or cancelled, so there is nothing to cancel.".to_string()
        }
        Text::AlreadyGetsReminders { role } => {
            format!("You already get the reminders for {}.", bold(role))
        }
        Text::StopReminders { command } => {
            format!("To stop them, use {}.", code(command))
        }
        Text::AlreadyStoppedReminders { role } => {
            format!("You already stopped the reminders for {}.", bold(role))
        }
        Text::GetReminders { command } => {
            format!("To get them again, use {}.", code(command))
        }
        Text::RoleNotHeld { role } => {
            format!("You do not have the role {}.", bold(role))
        }
        Text::OnlyItsMembersGetReminders => "Only its members get its reminders.".to_string(),
        Text::NoRoleMatches { typed } => {
            format!("No role of this server matches {}.", code(typed))
        }
        Text::CheckTheRoleName => "Check its name, or mention the role.".to_string(),
        Text::EveryoneCannotGetAccess => {
            "Access to a ticket cannot be given to everyone.".to_string()
        }
        Text::EveryoneCannotLoseAccess => {
            "Access to a ticket cannot be taken away from everyone.".to_string()
        }
        Text::NobodyHasThisRole { role } => {
            format!("Nobody has the role {}.", role.mention())
        }
        Text::ChooseAnotherRoleOrAMember => "Choose another role, or a member.".to_string(),
        Text::TooManyMembersInRole { role, count, max } => {
            format!(
                "{} has {}, and the limit is {max}.",
                role.mention(),
                counted(*count, "member", "members")
            )
        }
        Text::ChooseASmallerRoleOrMembers => {
            "Choose a smaller role, or name the members one by one.".to_string()
        }
        Text::NoCategoryNamed { name } => {
            format!("There is no category named {}.", code(name))
        }
        Text::SeeEveryCategory { command } => {
            format!("See them all with {}.", code(command))
        }
        Text::CategoryAlreadyExists { name } => {
            format!("There is already a category named {}.", code(name))
        }
        Text::ChooseAnotherName => "Choose another name.".to_string(),
        Text::TooManyEnabledCategories { max } => {
            format!("No more than {max} categories can be enabled.")
        }
        Text::DisableACategory { command } => {
            format!("Disable one with {}, then try again.", code(command))
        }
        Text::NoDiscordCategoryMatches { typed } => {
            format!("No Discord category matches {}.", code(typed))
        }
        Text::CheckTheDiscordCategory => "Check its name, then try again.".to_string(),
        Text::DiscordCategoryIsFull => "This Discord category is full.".to_string(),
        Text::ChooseAnotherOrFreeUpSpace => {
            "Choose another one, or delete some of its channels.".to_string()
        }
        Text::MessageDidNotReachTheTeam => "Your message did not reach the team.".to_string(),
        Text::OnlyMembersCanOpenATicket => {
            "Only members of the server can open a ticket.".to_string()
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
