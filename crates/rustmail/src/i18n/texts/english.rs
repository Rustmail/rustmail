use super::Text;
use super::markup::{alternatives, bold, code, numeric_date};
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
        Text::CloseSilently => "close without telling the user".to_string(),
        Text::CancelTheClosure => "cancel the scheduled closure".to_string(),
        Text::MissingArgument { name } => format!("The argument {} is missing.", code(name)),
        Text::OnlyOneDuration => "Only one duration can be given.".to_string(),
        Text::NotATime { typed } => format!("{} is not a time.", code(typed)),
        Text::NotAValidNumber { typed } => format!("{} is not a valid number.", code(typed)),
        Text::NumberTooLow { typed } => format!("{} is too low.", code(typed)),
        Text::NotAMemberOrRole { typed } => format!("{} is not a member or a role.", code(typed)),
        Text::NotARole { typed } => format!("{} is not a role.", code(typed)),
        Text::NotADiscordCategoryId { typed } => {
            format!("{} is not the ID of a Discord category.", code(typed))
        }
        Text::NotAStatus { typed } => format!("{} is not a status.", code(typed)),
        Text::NotASnippetKey { typed } => {
            format!("{} cannot be the key of a snippet.", code(typed))
        }
        Text::SnippetContentTooLong => "The content is too long.".to_string(),
        Text::NoSubcommandNamed { name } => format!("There is no subcommand named {}.", code(name)),
        Text::NotUnderstood { typed } => format!("{} was not understood.", code(typed)),
        Text::TimeSkippedByClockChange => {
            "This time does not exist today, because the clocks change.".to_string()
        }
        Text::ChooseAnotherTime => "Choose another time.".to_string(),
        Text::NothingToSend => "There is nothing to send.".to_string(),
        Text::OneOf { choices } => alternatives(choices, "or"),
        Text::NothingOr { keyword } => format!("nothing, or {}", code(keyword)),
        Text::CancelTheAlert => "cancel the alert".to_string(),
        Text::UserIdOrMention => "a user ID or a mention".to_string(),
        Text::MemberOrRole => "a member or a role, as an ID or a mention".to_string(),
        Text::RoleIdOrMention => "a role, as an ID or a mention".to_string(),
        Text::RoleNameOrMention => "the name of a role, or a mention".to_string(),
        Text::OneOfYourRoles => "one of your roles".to_string(),
        Text::BannedUser => "a user ID, a mention or a username".to_string(),
        Text::StaffReplyNumber => "the number written at the bottom of the staff reply".to_string(),
        Text::NewReplyContent => "the new text of the staff reply".to_string(),
        Text::ReplyContent => "the text to send".to_string(),
        Text::ReplyFile => "a file to send".to_string(),
        Text::HideYourName => "hide your name from the user".to_string(),
        Text::MessageSnippetOrFile => "a message, a snippet or a file".to_string(),
        Text::TypedReplyContent => {
            "some text, a snippet written as `{{key}}`, or an attached file".to_string()
        }
        Text::CommandName => "the name of a command".to_string(),
        Text::TicketLabel => "a label for this ticket, or nothing to remove it".to_string(),
        Text::TimeOfDay => "an hour and its minutes, from `00:00` to `23:59`".to_string(),
        Text::RolesToRemind => "the roles to ping, separated by commas".to_string(),
        Text::ReminderContent => "the text of the reminder".to_string(),
        Text::ReminderNumber => {
            "the number written at the bottom of the message that confirmed the reminder"
                .to_string()
        }
        Text::SnippetKey => "the key of the snippet: letters, digits, `-` and `_`".to_string(),
        Text::SnippetKeyOrOneOf { choices } => {
            format!("the key of a snippet, or {}", alternatives(choices, "or"))
        }
        Text::SnippetContent { max } => format!("the text of the snippet, up to {max} characters"),
        Text::DiscordCategoryName => "the name of a Discord category".to_string(),
        Text::DiscordCategoryId => "the ID of a Discord category".to_string(),
        Text::CategoryName => "the name of the category".to_string(),
        Text::CurrentCategoryName => "the current name of the category".to_string(),
        Text::NewCategoryName => "the new name of the category".to_string(),
        Text::CategoryDescription => "a short sentence about the category".to_string(),
        Text::CategoryEmoji => "an emoji for the button of the category".to_string(),
        Text::CategoryPosition => {
            "the place of the category in the list, as a whole number".to_string()
        }
        Text::SecondsAtLeast { min } => format!("a number of seconds, {min} or more"),
        Text::ExampleReply => "Your refund is on its way.".to_string(),
        Text::ExampleFile => "receipt.png".to_string(),
        Text::ExampleReminder => "Call the customer back".to_string(),
        Text::ExampleKeyword => "refund".to_string(),
        Text::ExampleCategory => "Billing".to_string(),
        Text::ExampleNewCategory => "Payments".to_string(),
        Text::ExampleCategoryDescription => "Invoices and refunds".to_string(),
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
        Text::TheTeamOpenedATicket => "The team opened a ticket with you.".to_string(),
        Text::WriteHereToAnswer => "Write here to answer.".to_string(),
        Text::WhatIsYourTicketAbout => "What is your ticket about?".to_string(),
        Text::WithoutAChoice { delay } => format!(
            "If you do not choose within {}, your ticket is sent as {}.",
            duration(*delay),
            bold(&write(&Text::GeneralCategory))
        ),
        Text::GeneralCategory => "General".to_string(),
        Text::WordsOfTheOwner { words } => words.clone(),
        Text::MessageDidNotReachTheTeam => "Your message did not reach the team.".to_string(),
        Text::SendItAgainOrGiveCode => {
            "Send it again in a few minutes. If it happens again, give this code to the team."
                .to_string()
        }
        Text::MessageNotSentDuringMaintenance => {
            "Your message was not sent: support is under maintenance.".to_string()
        }
        Text::SendItAgainLater => "Send it again later.".to_string(),
        Text::MessageNotSentWithALargeFile { max_megabytes } => {
            format!("Your message was not sent: a file is over {max_megabytes} MB.")
        }
        Text::SendASmallerFile => "Send a smaller file, or a link to it.".to_string(),
        Text::MessageNotSentWithoutTextOrFile => {
            "Your message was not sent: it has no text and no file.".to_string()
        }
        Text::WriteWordsInstead => {
            "Write some text instead. Stickers, polls and forwarded messages are not passed on."
                .to_string()
        }
        Text::OnlyMembersCanOpenATicket => {
            "Only members of the server can open a ticket.".to_string()
        }
        Text::TakesThisTicket => "Takes this ticket. Its channel gets your name.".to_string(),
        Text::ReleasesThisTicket => {
            "Releases this ticket, so that someone else can take it.".to_string()
        }
        Text::ShowsTheResponseTime => "Shows how fast the bot and Discord answer.".to_string(),
        Text::ShowsTheVersion => "Shows the version of Rustmail.".to_string(),
        Text::ShowsTheUserId => "Shows the ID of the user of this ticket.".to_string(),
        Text::RecoversMissedMessages => {
            "Adds the messages the bot missed to their tickets. The bot also does it \
             when it starts."
                .to_string()
        }
        Text::DeletesALeftoverChannel => {
            "Deletes the channel of a ticket whose user left the server, or a channel \
             left in the inbox category."
                .to_string()
        }
        Text::ClosesThisTicket => "Closes this ticket, now or after a delay.".to_string(),
        Text::AlertsYou => "Pings you the next time the user of this ticket writes.".to_string(),
        Text::ShowsABannedUser => {
            "Shows what was saved when a user was banned, such as their roles and the reason."
                .to_string()
        }
        Text::DeletesAStaffReply => {
            "Deletes a staff reply of this ticket, for the user too.".to_string()
        }
        Text::EditsAStaffReply => {
            "Changes the text of a staff reply of this ticket, for the user too.".to_string()
        }
        Text::ExplainsCommands => "Lists every command, or explains one of them.".to_string(),
        Text::ListsPastTickets => {
            "Lists the past tickets of a user, or of the user of this ticket.".to_string()
        }
        Text::MovesThisTicket => "Moves this ticket to another Discord category.".to_string(),
        Text::OpensATicket => "Opens a ticket with a user.".to_string(),
        Text::LabelsThisTicket => {
            "Adds a label to the name of this channel, or removes it.".to_string()
        }
        Text::ChangesTheStatus => {
            "Changes the status of the bot. Only bot admins can choose `maintenance`.".to_string()
        }
        Text::GivesAccess => {
            "Gives a member, or every member of a role, access to this ticket.".to_string()
        }
        Text::TakesAccessAway => {
            "Takes access to this ticket away from a member, or from every member of a role."
                .to_string()
        }
        Text::CancelsAReminder => "Cancels a reminder.".to_string(),
        Text::TurnsRemindersOnOrOff => {
            "Turns the reminders for one of your roles on or off.".to_string()
        }
        Text::SetsAReminder => {
            "Pings you, or the members of some roles, in this ticket at a set time. A \
             time that has passed means tomorrow."
                .to_string()
        }
        Text::TurnsRemindersBackOn => {
            "Turns the reminders for one of your roles back on.".to_string()
        }
        Text::TurnsRemindersOff => "Turns off the reminders for one of your roles.".to_string(),
        Text::SendsAStaffReply => "Sends a staff reply to the user of this ticket.".to_string(),
        Text::SendsAnAnonymousReply => {
            "Sends a staff reply that hides your name from the user of this ticket.".to_string()
        }
        Text::CreatesASnippet => "Creates a snippet.".to_string(),
        Text::ListsSnippets => "Lists every snippet.".to_string(),
        Text::ShowsASnippet => "Shows a snippet.".to_string(),
        Text::EditsASnippet => "Changes the content of a snippet.".to_string(),
        Text::DeletesASnippet => "Deletes a snippet.".to_string(),
        Text::SendsASnippet => "Sends a snippet to the user of this ticket.".to_string(),
        Text::CreatesACategory => "Creates a category.".to_string(),
        Text::ListsCategories => "Lists every category.".to_string(),
        Text::RenamesACategory => "Renames a category.".to_string(),
        Text::ReordersACategory => "Changes the place of a category in the list.".to_string(),
        Text::DeletesACategory => "Deletes a category.".to_string(),
        Text::OffersACategory => "Offers a category to users.".to_string(),
        Text::StopsOfferingACategory => "Stops offering a category to users.".to_string(),
        Text::LimitsTheChoiceTime => "Sets how long users have to choose a category.".to_string(),
        Text::AsksForACategory => "Asks users to choose a category.".to_string(),
        Text::StopsAskingForACategory => "Stops asking users to choose a category.".to_string(),
        Text::PingsARoleForACategory => {
            "Pings a role when a ticket opens in a category.".to_string()
        }
        Text::StopsPingingARoleForACategory => {
            "Stops pinging a role when a ticket opens in a category.".to_string()
        }
        Text::ListsTheRolesOfACategory => "Lists the roles pinged for a category.".to_string(),
        Text::RemovesTheRolesOfACategory => "Stops pinging any role for a category.".to_string(),
        Text::Commands => "Commands".to_string(),
        Text::SameNameOnBothSurfaces => {
            "Almost all of them work as text commands and as slash commands, with the \
             same name."
                .to_string()
        }
        Text::ExplainOneCommand { command } => {
            format!("For help with one of them, use {}.", code(command))
        }
        Text::AlsoWritten { command } => format!("Shorter: {}", code(command)),
        Text::Explained { written, meaning } => format!("{}: {}", code(written), write(meaning)),
        Text::SuchAs { expected, example } => {
            format!("{}, such as {}", write(expected), code(example))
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
