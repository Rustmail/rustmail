use crate::prelude::errors::*;

pub fn load_english_messages(dict: &mut ErrorDictionary) {
    dict.messages.insert(
        "discord.channel_not_found".to_string(),
        DictionaryMessage::new("Channel not found").with_description(
            "The specified channel doesn't exist or the rustmail doesn't have access to it",
        ),
    );
    dict.messages.insert(
        "discord.permission_denied".to_string(),
        DictionaryMessage::new("Permission denied").with_description(
            "The rustmail doesn't have the required permissions to perform this action",
        ),
    );
    dict.messages.insert(
        "discord.dm_creation_failed".to_string(),
        DictionaryMessage::new("Failed to create DM channel")
            .with_description("Couldn't create a direct message channel with the user"),
    );
    dict.messages.insert(
        "discord.attachment_too_large".to_string(),
        DictionaryMessage::new("Your attachment is too large! Discord has a file size limit of 8 MB for attachments. Please reduce the file size or send a link."),
    );
    dict.messages.insert(
        "command.command_failed".to_string(),
        DictionaryMessage::new("Command failed: {error}")
            .with_description("The command could not be completed"),
    );
    dict.messages.insert(
        "command.unknown_slash_command".to_string(),
        DictionaryMessage::new("Unknown Slash Command: {command}"),
    );
    dict.messages.insert(
        "command.insufficient_permissions".to_string(),
        DictionaryMessage::new("Insufficient permissions")
            .with_description("You don't have the required permissions to use this command"),
    );
    dict.messages.insert(
        "message.number_not_found".to_string(),
        DictionaryMessage::new("Message #{number} not found")
            .with_description("No message with this number exists"),
    );
    dict.messages.insert(
        "message.send_failed".to_string(),
        DictionaryMessage::new("Failed to send message")
            .with_description("An error occurred while sending the message"),
    );
    dict.messages.insert(
        "message.not_delivered".to_string(),
        DictionaryMessage::new("Your message did not reach the team. You can send it again."),
    );
    dict.messages.insert(
        "message.too_long".to_string(),
        DictionaryMessage::new("Message is too long")
            .with_description("Discord messages cannot exceed 2000 characters"),
    );
    dict.messages.insert(
        "validation.out_of_range".to_string(),
        DictionaryMessage::new("Value out of range: {range}")
            .with_description("The value must be within the specified range"),
    );
    dict.messages.insert(
        "validation.required_field_missing".to_string(),
        DictionaryMessage::new("Required field missing: {field}")
            .with_description("This field is required and cannot be empty"),
    );
    dict.messages.insert(
        "success.message_sent".to_string(),
        DictionaryMessage::new("Message sent successfully! (Message #{number})")
            .with_description("Your message has been delivered")
            .with_help("Use `{prefix}edit {number}` to modify this message"),
    );
    dict.messages.insert(
        "success.message_edited".to_string(),
        DictionaryMessage::new("Message edited successfully")
            .with_description("The message has been updated in both the thread and DM"),
    );
    dict.messages.insert(
        "success.thread_created".to_string(),
        DictionaryMessage::new("Support thread created")
            .with_description("A new support thread has been created for you"),
    );
    dict.messages
        .insert("general.yes".to_string(), DictionaryMessage::new("Yes"));
    dict.messages
        .insert("general.no".to_string(), DictionaryMessage::new("No"));
    dict.messages.insert(
        "thread.closed".to_string(),
        DictionaryMessage::new("Thank you for contacting support! Your ticket is now closed.")
            .with_description("The support ticket has been closed and the conversation ended."),
    );
    dict.messages.insert(
        "thread.ask_to_close".to_string(),
        DictionaryMessage::new("Close"),
    );
    dict.messages.insert(
        "thread.ask_to_keep_open".to_string(),
        DictionaryMessage::new("Keep open"),
    );
    dict.messages.insert(
        "thread.thread_closing".to_string(),
        DictionaryMessage::new(
            "The ticket will close in {seconds} seconds at the request of {user}.",
        ),
    );
    dict.messages.insert(
        "thread.will_remain_open".to_string(),
        DictionaryMessage::new("The thread will remain open."),
    );
    dict.messages.insert(
        "thread.ask_create_ticket".to_string(),
        DictionaryMessage::new("This channel was created in the support ticket category. Would you like to create one?")
    );
    dict.messages.insert(
        "thread.modal_to_create_ticket".to_string(),
        DictionaryMessage::new("Create a ticket"),
    );
    dict.messages.insert(
        "thread.created".to_string(),
        DictionaryMessage::new("Ticket created: {channel}")
            .with_description("A new support ticket was opened or retrieved"),
    );
    dict.messages.insert(
        "reply.send_failed_thread".to_string(),
        DictionaryMessage::new("Failed to send the message to the channel.")
            .with_description("The rustmail could not send the message to the thread channel."),
    );
    dict.messages.insert(
        "edit.modification_from_user".to_string(),
        DictionaryMessage::new(
            "The user edited their message.\n\nBefore:\n{before}\n\nAfter:\n{after}\n\nLink: {link}",
        ),
    );
    dict.messages.insert(
        "edit.modification_from_staff".to_string(),
        DictionaryMessage::new(
            "A staff edited their message.\n\nBefore:\n{before}\n\nAfter:\n{after}\n\nLink: {link}",
        ),
    );
    dict.messages.insert(
        "reply_numbering.confirmation".to_string(),
        DictionaryMessage::new("✅ Message sent! (Message #{number}) - Use `{prefix}edit {number}` to edit this message.")
            .with_description("Confirmation after sending a message with its number."),
    );
    dict.messages.insert(
        "reply_numbering.preview".to_string(),
        DictionaryMessage::new("(Message #{number} - Use `{prefix}edit {number}` to edit)")
            .with_description("Preview of the message number for editing."),
    );
    dict.messages.insert(
        "reply_numbering.footer".to_string(),
        DictionaryMessage::new("Message #{number} • {prefix}edit {number} to edit")
            .with_description("Footer for embeds with message number and edit command."),
    );
    dict.messages.insert(
        "reply_numbering.text_footer".to_string(),
        DictionaryMessage::new("*Message #{number} - `{prefix}edit {number}` to edit*")
            .with_description(
                "Footer for plain text messages with message number and edit command.",
            ),
    );
    dict.messages.insert(
        "server.not_in_community".to_string(),
        DictionaryMessage::new("User not found in community server")
            .with_description("The user must be a member of the community server"),
    );
    dict.messages.insert(
        "user.left_server".to_string(),
        DictionaryMessage::new("❌ **ERROR** : Unable to send message because user **{username}** is no longer a member of the community server.")
            .with_description("The user has left the community server"),
    );
    dict.messages.insert(
        "user.left_server_close".to_string(),
        DictionaryMessage::new("ℹ️ **INFORMATION** : The ticket has been closed. User **{username}** is no longer a member of the community server, so no closure message was sent to them.")
            .with_description("Information when closing a ticket for a user who has left"),
    );
    dict.messages.insert(
        "user.left_server_notification".to_string(),
        DictionaryMessage::new("⚠️ **ALERT** : User **{username}** (ID: {user_id}) has left the server.\n\nThe thread remains open but you can no longer send messages to this user.")
            .with_description("Notification when a user leaves the server"),
    );
    dict.messages.insert(
        "reply.user_not_found".to_string(),
        DictionaryMessage::new("User not found")
            .with_description("The user doesn't exist or is not accessible"),
    );

    dict.messages.insert(
        "recovery.messages_recovered".to_string(),
        DictionaryMessage::new("📥 **{count} message(s) recovered** during rustmail downtime")
            .with_description("Notification of recovered missing messages"),
    );
    dict.messages.insert(
        "recovery.summary".to_string(),
        DictionaryMessage::new("Recovery completed: {total} messages recovered in {threads} threads ({failed} failures)")
            .with_description("Summary of message recovery"),
    );
    dict.messages.insert(
        "recovery.started".to_string(),
        DictionaryMessage::new("🔄 Starting recovery of missing messages...")
            .with_description("Recovery start notification"),
    );
    dict.messages.insert(
        "recovery.completed".to_string(),
        DictionaryMessage::new("✅ Message recovery completed")
            .with_description("Recovery completion notification"),
    );
    dict.messages.insert(
        "alert.not_in_thread".to_string(),
        DictionaryMessage::new("❌ This command can only be used in a support thread")
            .with_description("The alert command must be used in a thread channel"),
    );
    dict.messages.insert(
        "alert.set_failed".to_string(),
        DictionaryMessage::new("You already have an alert for this thread!"),
    );
    dict.messages.insert(
        "alert.confirmation".to_string(),
        DictionaryMessage::new(
            "🔔 Alert set! You will be notified when {user} sends their next message",
        )
        .with_description("Confirmation that the alert has been set"),
    );
    dict.messages.insert(
        "alert.ping_message".to_string(),
        DictionaryMessage::new("**New message received from {user}!**")
            .with_description("Ping staff when user sends a new message after alert command"),
    );
    dict.messages.insert(
        "alert.cancel_failed".to_string(),
        DictionaryMessage::new("❌ Failed to cancel alert")
            .with_description("An error occurred while canceling the alert"),
    );
    dict.messages.insert(
        "alert.cancel_confirmation".to_string(),
        DictionaryMessage::new(
            "🔕 Alert canceled! You will no longer be notified when {user} sends message",
        )
        .with_description("Confirmation that the alert has been canceled"),
    );
    dict.messages.insert(
        "move_thread.not_in_thread".to_string(),
        DictionaryMessage::new("❌ This command can only be used in a support thread")
            .with_description("The move_thread command must be used in a thread channel"),
    );
    dict.messages.insert(
        "move_thread.failed_to_fetch_categories".to_string(),
        DictionaryMessage::new("❌ Failed to fetch server categories").with_description(
            "The rustmail couldn't retrieve the list of categories from the server",
        ),
    );
    dict.messages.insert(
        "move_thread.category_not_found".to_string(),
        DictionaryMessage::new("❌ Category '{category}' not found")
            .with_description("No category with that name exists on the server"),
    );
    dict.messages.insert(
        "move_thread.failed_to_move".to_string(),
        DictionaryMessage::new("❌ Failed to move_thread thread to the specified category")
            .with_description("An error occurred while moving the thread"),
    );
    dict.messages.insert(
        "move_thread.success".to_string(),
        DictionaryMessage::new("✅ Thread moved to category **{category}** by <@{staff}>")
            .with_description("The thread has been successfully moved to the new category"),
    );
    dict.messages.insert(
        "new_thread.user_has_thread".to_string(),
        DictionaryMessage::new("❌ This user already has an active support thread")
            .with_description("The user already has an open thread"),
    );
    dict.messages.insert(
        "new_thread.user_not_found".to_string(),
        DictionaryMessage::new("❌ User not found")
            .with_description("The specified user doesn't exist or is not accessible"),
    );
    dict.messages.insert(
        "new_thread.user_not_in_community".to_string(),
        DictionaryMessage::new("❌ User is not a member of the community server")
            .with_description("The user must be in the community server to create a thread"),
    );
    dict.messages.insert(
        "new_thread.user_is_a_bot".to_string(),
        DictionaryMessage::new("❌ You cannot create a thread for a rustmail user."),
    );
    dict.messages.insert(
        "new_thread.channel_creation_failed".to_string(),
        DictionaryMessage::new("❌ Failed to create support thread channel")
            .with_description("An error occurred while creating the thread channel"),
    );
    dict.messages.insert(
        "new_thread.database_error".to_string(),
        DictionaryMessage::new("❌ Failed to create thread in database")
            .with_description("An error occurred while saving the thread to the database"),
    );
    dict.messages.insert(
        "new_thread.welcome_message".to_string(),
        DictionaryMessage::new("🎫 **Support thread created for {user}**\n\nThis thread has been created by staff. You can now communicate with the support team.")
            .with_description("Welcome message in the newly created thread"),
    );
    dict.messages.insert(
        "new_thread.dm_notification".to_string(),
        DictionaryMessage::new("🎫 **Support thread opened**\n\nA staff member has initiated a support conversation with you. You can now communicate with the support team.")
            .with_description("DM notification sent to the user when a thread is created"),
    );
    dict.messages.insert(
        "new_thread.success_with_dm".to_string(),
        DictionaryMessage::new("✅ Support thread created for {user} in {channel_id} by {staff}\n\nDM notification sent successfully.")
            .with_description("Success message when thread is created and DM is sent"),
    );
    dict.messages.insert(
        "new_thread.success_without_dm".to_string(),
        DictionaryMessage::new("✅ Support thread created for {user} in <#{channel_id}> by {staff}\n\n🔇 Opened silently — no notification sent to the user.")
            .with_description("Success message when thread is opened silently (no DM)"),
    );
    dict.messages.insert(
        "delete.not_in_thread".to_string(),
        DictionaryMessage::new("❌ This command can only be used in a support thread")
            .with_description("The delete command must be used in a thread channel"),
    );
    dict.messages.insert(
        "delete.message_not_found".to_string(),
        DictionaryMessage::new("❌ Message #{number} not found")
            .with_description("No message with this number exists in this thread"),
    );
    dict.messages.insert(
        "delete.database_delete_failed".to_string(),
        DictionaryMessage::new("❌ Failed to delete message from database")
            .with_description("An error occurred while deleting the message from the database"),
    );
    dict.messages.insert(
        "delete.success".to_string(),
        DictionaryMessage::new("✅ Message #{number} has been deleted successfully")
            .with_description("Confirmation that the message has been deleted"),
    );
    dict.messages.insert(
        "delete.removed_by_user".to_string(),
        DictionaryMessage::new("User {userid} deleted their message: \n\n{content}")
            .with_description(
                "Log entry when the end user deletes their DM message (mirrored in thread)",
            )
            .with_help("Parameters: content, number (optional if staff message)"),
    );
    dict.messages.insert(
        "delete.removed_by_staff".to_string(),
        DictionaryMessage::new("Staff {userid} deleted a message: \n\n{content}")
            .with_description("Log entry when a staff member deletes a message inside the thread or via DM mirror")
            .with_help("Parameters: content, number (optional), link (optional)"),
    );
    dict.messages.insert(
        "add_staff.add_success".to_string(),
        DictionaryMessage::new("The user {user} has been added to the ticket successfully."),
    );
    dict.messages.insert(
        "add_staff.remove_success".to_string(),
        DictionaryMessage::new("The user {user} has been removed from the ticket successfully."),
    );
    dict.messages.insert(
        "add_staff.role_add_success".to_string(),
        DictionaryMessage::new("Added {count} member(s) of role {role} to the ticket."),
    );
    dict.messages.insert(
        "add_staff.role_add_partial".to_string(),
        DictionaryMessage::new(
            "Added {added}/{total} member(s) of role {role} to the ticket. {failed} could not be added.",
        ),
    );
    dict.messages.insert(
        "add_staff.role_remove_success".to_string(),
        DictionaryMessage::new("Removed {count} member(s) of role {role} from the ticket."),
    );
    dict.messages.insert(
        "add_staff.role_remove_partial".to_string(),
        DictionaryMessage::new(
            "Removed {removed}/{total} member(s) of role {role} from the ticket. {failed} could not be removed.",
        ),
    );
    dict.messages.insert(
        "id.show_id".to_string(),
        DictionaryMessage::new("ID of {user} : {id}"),
    );
    dict.messages.insert(
        "close.closure_canceled".to_string(),
        DictionaryMessage::new("Closure canceled."),
    );
    dict.messages.insert(
        "close.auto_canceled_on_message".to_string(),
        DictionaryMessage::new(
            "Scheduled closure has been automatically canceled because a message was received.",
        ),
    );
    dict.messages.insert(
        "close.replacing_existing_closure".to_string(),
        DictionaryMessage::new("⚠️ Warning: A closure was already scheduled in {old_time}. It will be replaced by the new one."),
    );
    dict.messages.insert(
        "close.closing".to_string(),
        DictionaryMessage::new("This ticket will be closed in {time}."),
    );
    dict.messages.insert(
        "close.silent_closing".to_string(),
        DictionaryMessage::new("This ticket will be closed silently in {time}."),
    );
    dict.messages.insert(
        "logs.ticket_closed".to_string(),
        DictionaryMessage::new("Ticket closed by <@{staff}> for user **{username}** (ID: {user_id})\n[View log on panel]({panel_url})"),
    );
    dict.messages.insert(
        "feature.not_implemented".to_string(),
        DictionaryMessage::new("This feature is not yet implemented."),
    );
    dict.messages.insert(
        "slash_command.id_command_description".to_string(),
        DictionaryMessage::new("Get ID of the user in the thread"),
    );
    dict.messages.insert(
        "slash_command.move_command_description".to_string(),
        DictionaryMessage::new("Move the current thread to another category"),
    );
    dict.messages.insert(
        "slash_command.move_command_name_argument".to_string(),
        DictionaryMessage::new("The name of the category to move the thread to"),
    );
    dict.messages.insert(
        "slash_command.new_thread_command_description".to_string(),
        DictionaryMessage::new("Create a new support thread for a user"),
    );
    dict.messages.insert(
        "slash_command.new_thread_user_id_argument".to_string(),
        DictionaryMessage::new("The ID of the user to create the thread for"),
    );
    dict.messages.insert(
        "slash_command.close_command_description".to_string(),
        DictionaryMessage::new("Close the current thread"),
    );
    dict.messages.insert(
        "slash_command.close_time_before_close_argument".to_string(),
        DictionaryMessage::new("The time to wait before closing the ticket (ex: 1s, 1m, 1h, 1d)"),
    );
    dict.messages.insert(
        "slash_command.close_silent_argument".to_string(),
        DictionaryMessage::new("Set to true to close the ticket without notifying the user"),
    );
    dict.messages.insert(
        "slash_command.close_cancel_argument".to_string(),
        DictionaryMessage::new("Set to true to cancel a scheduled closure"),
    );
    dict.messages.insert(
        "slash_command.edit_command_description".to_string(),
        DictionaryMessage::new("Edit a previously sent message"),
    );
    dict.messages.insert(
        "slash_command.edit_message_id_argument".to_string(),
        DictionaryMessage::new("The ID of the message to edit. You can find this ID by looking at the bottom of the message."),
    );
    dict.messages.insert(
        "slash_command.edit_message_argument".to_string(),
        DictionaryMessage::new("The new content for the message."),
    );
    dict.messages.insert(
        "slash_command.add_staff_command_description".to_string(),
        DictionaryMessage::new(
            "Add a staff member to the current ticket to which he does not have access",
        ),
    );
    dict.messages.insert(
        "slash_command.add_staff_target_argument".to_string(),
        DictionaryMessage::new("The user or role to add to the ticket"),
    );
    dict.messages.insert(
        "slash_command.remove_staff_command_description".to_string(),
        DictionaryMessage::new("Remove a staff member from the current ticket"),
    );
    dict.messages.insert(
        "slash_command.remove_staff_target_argument".to_string(),
        DictionaryMessage::new("The user or role to remove from the ticket"),
    );
    dict.messages.insert(
        "slash_command.alert_command_description".to_string(),
        DictionaryMessage::new(
            "Set or cancel an alert for the next message from the user in this thread",
        ),
    );
    dict.messages.insert(
        "slash_command.alert_cancel_argument".to_string(),
        DictionaryMessage::new("Set to true to cancel the alert"),
    );
    dict.messages.insert(
        "slash_command.force_close_command_description".to_string(),
        DictionaryMessage::new("Force close the current thread which the user has left the server"),
    );
    dict.messages.insert(
        "slash_command.reply_command_description".to_string(),
        DictionaryMessage::new("Send a message to the user in this thread"),
    );
    dict.messages.insert(
        "slash_command.reply_message_argument_description".to_string(),
        DictionaryMessage::new("The content of the message to send to the user"),
    );
    dict.messages.insert(
        "slash_command.reply_snippet_argument_description".to_string(),
        DictionaryMessage::new("Use a snippet instead of typing a message"),
    );
    dict.messages.insert(
        "slash_command.reply_attachment_argument_description".to_string(),
        DictionaryMessage::new("An optional attachment to send to the user"),
    );
    dict.messages.insert(
        "slash_command.reply_anonymous_argument_description".to_string(),
        DictionaryMessage::new("Send the message anonymously"),
    );
    dict.messages.insert(
        "slash_command.delete_command_description".to_string(),
        DictionaryMessage::new("Delete a message from the thread and the user's DM"),
    );
    dict.messages.insert(
        "slash_command.delete_message_id_argument_description".to_string(),
        DictionaryMessage::new("The ID of the message to delete. You can find this ID by looking at the bottom of the message."),
    );
    dict.messages.insert(
        "slash_command.recover_command_description".to_string(),
        DictionaryMessage::new(
            "Retrieve messages missed during the rustmail's downtime (This process is automatic).",
        ),
    );
    dict.messages.insert(
        "slash_command.help_command_description".to_string(),
        DictionaryMessage::new("Show the help message"),
    );
    dict.messages.insert(
        "reminder.registered_without_content".to_string(),
        DictionaryMessage::new("⏰ Reminder scheduled for **{time}** ({remaining_time})"),
    );
    dict.messages.insert(
        "reminder.registered_with_content".to_string(),
        DictionaryMessage::new(
            "⏰ Reminder scheduled for **{time}** ({remaining_time})\n\n{content}",
        ),
    );
    dict.messages.insert(
        "reminder.registered_without_content_roles".to_string(),
        DictionaryMessage::new(
            "⏰ Reminder for {roles} scheduled for **{time}** ({remaining_time})",
        ),
    );
    dict.messages.insert(
        "reminder.registered_with_content_roles".to_string(),
        DictionaryMessage::new(
            "⏰ Reminder for {roles} scheduled for **{time}** ({remaining_time})\n\n{content}",
        ),
    );
    dict.messages.insert(
        "reminder.show_with_content".to_string(),
        DictionaryMessage::new("⏰ Reminder <@{user}>: \n\n{content} !"),
    );
    dict.messages.insert(
        "reminder.show_without_content".to_string(),
        DictionaryMessage::new("⏰ Reminder <@{user}>!"),
    );
    dict.messages.insert(
        "reminder.show_with_content_roles".to_string(),
        DictionaryMessage::new("⏰ Reminder for {roles}: \n\n{content} !"),
    );
    dict.messages.insert(
        "reminder.show_without_content_roles".to_string(),
        DictionaryMessage::new("⏰ Reminder for {roles}!"),
    );
    dict.messages.insert(
        "slash_command.add_reminder_command_description".to_string(),
        DictionaryMessage::new("Add a reminder for yourself"),
    );
    dict.messages.insert(
        "slash_command.add_reminder_time_argument_description".to_string(),
        DictionaryMessage::new("The time when the reminder should trigger (format: HH:MM)"),
    );
    dict.messages.insert(
        "slash_command.add_reminder_content_argument_description".to_string(),
        DictionaryMessage::new("Optional content for the reminder"),
    );
    dict.messages.insert(
        "remove_reminder.confirmation".to_string(),
        DictionaryMessage::new("Reminder **#{id}** has been removed successfully"),
    );
    dict.messages.insert(
        "slash_command.remove_reminder_command_description".to_string(),
        DictionaryMessage::new("Remove one of your reminders"),
    );
    dict.messages.insert(
        "slash_command.remove_reminder_id_argument".to_string(),
        DictionaryMessage::new("The ID of the reminder to remove"),
    );
    dict.messages.insert(
        "reminder_subscription.subscribed".to_string(),
        DictionaryMessage::new("You are now subscribed to reminders for the **{role}** role."),
    );
    dict.messages.insert(
        "reminder_subscription.unsubscribed".to_string(),
        DictionaryMessage::new("You are now unsubscribed from reminders for the **{role}** role."),
    );
    dict.messages.insert(
        "slash_command.reminder_subscribe_description".to_string(),
        DictionaryMessage::new("Subscribe or unsubscribe from role-based reminders"),
    );
    dict.messages.insert(
        "slash_command.reminder_action_argument".to_string(),
        DictionaryMessage::new("Action to perform (subscribe/unsubscribe)"),
    );
    dict.messages.insert(
        "slash_command.reminder_role_argument".to_string(),
        DictionaryMessage::new("The role to modify subscription for"),
    );
    dict.messages.insert(
        "slash_command.add_reminder_roles_argument_description".to_string(),
        DictionaryMessage::new("Roles to target (comma-separated, e.g., dev,mod)"),
    );
    dict.messages.insert(
        "logs_command.next".to_string(),
        DictionaryMessage::new("Next"),
    );
    dict.messages.insert(
        "logs_command.prev".to_string(),
        DictionaryMessage::new("Previous"),
    );
    dict.messages.insert(
        "slash_commands.logs_command_description".to_string(),
        DictionaryMessage::new("View the logs of a specific user"),
    );
    dict.messages.insert(
        "slash_commands.logs_id_argument_description".to_string(),
        DictionaryMessage::new("The ID of the user to view logs for"),
    );
    dict.messages.insert(
        "slash_commands.no_logs_found".to_string(),
        DictionaryMessage::new("No logs found for this user."),
    );
    dict.messages.insert(
        "new_thread.show_logs".to_string(),
        DictionaryMessage::new(
            "This user has {count} previous rustmail ticket(s). Use `{prefix}logs` to view them.",
        ),
    );
    dict.messages.insert(
        "reminder.reminder_already_exists".to_string(),
        DictionaryMessage::new("You already have a reminder scheduled for that time."),
    );
    dict.messages.insert(
        "take.confirmation".to_string(),
        DictionaryMessage::new("The ticket is now taken by {staff}.\nDue to **Discord's API**, the channel name change may take up to **10 minutes**."),
    );
    dict.messages.insert(
        "take.confirmation_rate_limited".to_string(),
        DictionaryMessage::new("The ticket is now taken by {staff}.\n⚠️ **Discord's API** enforces a limit of **2** channel name updates every **10 minutes**. The change will be **__automatically__** applied once the cooldown expires."),
    );
    dict.messages.insert(
        "take.timeout".to_string(),
        DictionaryMessage::new(
            "⚠️ **Discord’s API** enforces a limit of **2** channel updates every **10 minutes**.
            The action will be **__automatically__** applied once the cooldown expires.",
        ),
    );
    dict.messages.insert(
        "slash_command.take_command_description".to_string(),
        DictionaryMessage::new("Take ownership of the current ticket."),
    );
    dict.messages.insert(
        "slash_command.take_command_description".to_string(),
        DictionaryMessage::new("Take ownership of the current ticket."),
    );
    dict.messages.insert(
        "slash_command.release_command_description".to_string(),
        DictionaryMessage::new("Release ownership of the current ticket."),
    );
    dict.messages.insert(
        "release.confirmation".to_string(),
        DictionaryMessage::new("The ticket has been released by {staff}.\nDue to **Discord's API**, the channel name change may take up to **10 minutes**."),
    );
    dict.messages.insert(
        "release.confirmation_rate_limited".to_string(),
        DictionaryMessage::new("The ticket has been released by {staff}.\n⚠️ **Discord's API** enforces a limit of **2** channel name updates every **10 minutes**. The change will be **__automatically__** applied once the cooldown expires."),
    );
    dict.messages.insert(
        "rename.confirmation".to_string(),
        DictionaryMessage::new("The ticket has been renamed to **{label}**.\nDue to **Discord's API**, the channel name change may take up to **10 minutes**."),
    );
    dict.messages.insert(
        "rename.confirmation_rate_limited".to_string(),
        DictionaryMessage::new("The ticket has been renamed to **{label}**.\n⚠️ **Discord's API** enforces a limit of **2** channel name updates every **10 minutes**. The change will be **__automatically__** applied once the cooldown expires."),
    );
    dict.messages.insert(
        "rename.cleared".to_string(),
        DictionaryMessage::new("The ticket label has been cleared.\nDue to **Discord's API**, the channel name change may take up to **10 minutes**."),
    );
    dict.messages.insert(
        "rename.cleared_rate_limited".to_string(),
        DictionaryMessage::new("The ticket label has been cleared.\n⚠️ **Discord's API** enforces a limit of **2** channel name updates every **10 minutes**. The change will be **__automatically__** applied once the cooldown expires."),
    );
    dict.messages.insert(
        "slash_command.rename_command_description".to_string(),
        DictionaryMessage::new("Rename the current ticket with a custom label."),
    );
    dict.messages.insert(
        "slash_command.rename_label_option".to_string(),
        DictionaryMessage::new("The label to display (leave empty to clear)."),
    );
    dict.messages.insert(
        "slash_command.baninfo_command_description".to_string(),
        DictionaryMessage::new(
            "Show information recorded when a user was banned (roles, reason, executor).",
        ),
    );
    dict.messages.insert(
        "slash_command.baninfo_query_option".to_string(),
        DictionaryMessage::new("User ID or username to look up among banned users."),
    );
    dict.messages.insert(
        "baninfo.title".to_string(),
        DictionaryMessage::new("Banned user information"),
    );
    dict.messages.insert(
        "baninfo.not_found".to_string(),
        DictionaryMessage::new("No banned user matches `{query}`."),
    );
    dict.messages.insert(
        "baninfo.multiple_matches".to_string(),
        DictionaryMessage::new(
            "Several banned users matched. Re-run the command with the user ID:",
        ),
    );
    dict.messages.insert(
        "baninfo.roles_unknown".to_string(),
        DictionaryMessage::new("Unknown (user was not tracked before the ban)"),
    );
    dict.messages.insert(
        "baninfo.label.username".to_string(),
        DictionaryMessage::new("Username"),
    );
    dict.messages.insert(
        "baninfo.label.nickname".to_string(),
        DictionaryMessage::new("Nickname"),
    );
    dict.messages.insert(
        "baninfo.label.user_id".to_string(),
        DictionaryMessage::new("User"),
    );
    dict.messages.insert(
        "baninfo.label.joined_at".to_string(),
        DictionaryMessage::new("Joined at"),
    );
    dict.messages.insert(
        "baninfo.label.banned_at".to_string(),
        DictionaryMessage::new("Banned at"),
    );
    dict.messages.insert(
        "baninfo.label.banned_by".to_string(),
        DictionaryMessage::new("Banned by"),
    );
    dict.messages.insert(
        "baninfo.label.reason".to_string(),
        DictionaryMessage::new("Reason"),
    );
    dict.messages.insert(
        "baninfo.label.roles".to_string(),
        DictionaryMessage::new("Roles"),
    );
    dict.messages.insert(
        "slash_command.help_command_argument_desc".to_string(),
        DictionaryMessage::new("The command to get help with"),
    );
    dict.messages.insert(
        "slash_command.ping_command_desc".to_string(),
        DictionaryMessage::new("Check the Discord bot latency."),
    );
    dict.messages.insert(
        "slash_command.version_command_desc".to_string(),
        DictionaryMessage::new("Show the Rustmail version currently running."),
    );
    dict.messages.insert(
        "version_command.current".to_string(),
        DictionaryMessage::new(
            "## Rustmail\n\nRunning version: **v{version}**\nSource code: {repository}",
        ),
    );
    dict.messages.insert(
        "update.available".to_string(),
        DictionaryMessage::new("-# A new Rustmail version is available: **{latest}** (currently running **v{current}**) - {url}"),
    );
    dict.messages.insert(
        "slash_command.ping_command".to_string(),
        DictionaryMessage::new("## Latency\n\nGateway latency: **{gateway_latency}** ms\nMinimal REST latency (GET /gateway): **{api_latency}** ms\nREST latency (message send): **{message_latency}** ms"),
    );

    dict.messages.insert(
        "slash_command.snippet_command_description".to_string(),
        DictionaryMessage::new("Manage message snippets/templates"),
    );
    dict.messages.insert(
        "slash_command.snippet_create_description".to_string(),
        DictionaryMessage::new("Create a new snippet"),
    );
    dict.messages.insert(
        "slash_command.snippet_list_description".to_string(),
        DictionaryMessage::new("List all snippets"),
    );
    dict.messages.insert(
        "slash_command.snippet_show_description".to_string(),
        DictionaryMessage::new("Show a snippet"),
    );
    dict.messages.insert(
        "slash_command.snippet_edit_description".to_string(),
        DictionaryMessage::new("Edit a snippet"),
    );
    dict.messages.insert(
        "slash_command.snippet_delete_description".to_string(),
        DictionaryMessage::new("Delete a snippet"),
    );
    dict.messages.insert(
        "slash_command.snippet_use_description".to_string(),
        DictionaryMessage::new("Use a snippet to reply in a ticket"),
    );
    dict.messages.insert(
        "slash_command.snippet_key_argument".to_string(),
        DictionaryMessage::new("Snippet key (alphanumeric, dashes, underscores)"),
    );
    dict.messages.insert(
        "slash_command.snippet_content_argument".to_string(),
        DictionaryMessage::new("Snippet content (max 4000 characters)"),
    );
    dict.messages.insert(
        "slash_command.reply_snippet_argument".to_string(),
        DictionaryMessage::new("Use a snippet instead of typing a message"),
    );

    dict.messages.insert(
        "snippet.created".to_string(),
        DictionaryMessage::new("Snippet `{key}` created successfully!"),
    );
    dict.messages.insert(
        "snippet.creation_failed".to_string(),
        DictionaryMessage::new("Failed to create snippet: {error}"),
    );
    dict.messages.insert(
        "snippet.updated".to_string(),
        DictionaryMessage::new("Snippet `{key}` updated successfully!"),
    );
    dict.messages.insert(
        "snippet.update_failed".to_string(),
        DictionaryMessage::new("Failed to update snippet: {error}"),
    );
    dict.messages.insert(
        "snippet.deleted".to_string(),
        DictionaryMessage::new("Snippet `{key}` deleted successfully!"),
    );
    dict.messages.insert(
        "snippet.deletion_failed".to_string(),
        DictionaryMessage::new("Failed to delete snippet: {error}"),
    );
    dict.messages.insert(
        "snippet.list_empty".to_string(),
        DictionaryMessage::new("No snippets found."),
    );
    dict.messages.insert(
        "snippet.no_snippets_found".to_string(),
        DictionaryMessage::new("No snippets found."),
    );
    dict.messages.insert(
        "snippet.list_title".to_string(),
        DictionaryMessage::new("📝 Available Snippets"),
    );
    dict.messages.insert(
        "snippet.list_more".to_string(),
        DictionaryMessage::new("...and {count} more"),
    );
    dict.messages.insert(
        "snippet.show_title".to_string(),
        DictionaryMessage::new("📝 Snippet: {key}"),
    );
    dict.messages.insert(
        "snippet.created_by".to_string(),
        DictionaryMessage::new("Created by"),
    );
    dict.messages.insert(
        "snippet.created_at".to_string(),
        DictionaryMessage::new("Created at"),
    );
    dict.messages.insert(
        "snippet.used".to_string(),
        DictionaryMessage::new("Snippet '**{key}**' used successfully!"),
    );
    dict.messages.insert(
        "audit_log.reason".to_string(),
        DictionaryMessage::new("Reason"),
    );
    dict.messages.insert(
        "audit_log.channel".to_string(),
        DictionaryMessage::new("Channel"),
    );
    dict.messages.insert(
        "audit_log.target".to_string(),
        DictionaryMessage::new("Target"),
    );
    dict.messages.insert(
        "audit_log.unknown".to_string(),
        DictionaryMessage::new("Unknown"),
    );
    dict.messages.insert(
        "audit_log.unknown_action".to_string(),
        DictionaryMessage::new("Unknown Action (code: {code})"),
    );
    dict.messages.insert(
        "audit_log.member.kick".to_string(),
        DictionaryMessage::new("Member Kicked"),
    );
    dict.messages.insert(
        "audit_log.member.prune".to_string(),
        DictionaryMessage::new("Members Pruned"),
    );
    dict.messages.insert(
        "audit_log.member.ban_add".to_string(),
        DictionaryMessage::new("Member Banned"),
    );
    dict.messages.insert(
        "audit_log.member.ban_remove".to_string(),
        DictionaryMessage::new("Member Unbanned"),
    );
    dict.messages.insert(
        "audit_log.member.update".to_string(),
        DictionaryMessage::new("Member Updated"),
    );
    dict.messages.insert(
        "audit_log.member.role_update".to_string(),
        DictionaryMessage::new("Member Roles Updated"),
    );
    dict.messages.insert(
        "audit_log.member.move".to_string(),
        DictionaryMessage::new("Member Moved"),
    );
    dict.messages.insert(
        "audit_log.member.disconnect".to_string(),
        DictionaryMessage::new("Member Disconnected"),
    );
    dict.messages.insert(
        "audit_log.member.member_move".to_string(),
        DictionaryMessage::new("Member Moved"),
    );
    dict.messages.insert(
        "audit_log.member.member_disconnect".to_string(),
        DictionaryMessage::new("Member Disconnected"),
    );
    dict.messages.insert(
        "audit_log.member.bot_add".to_string(),
        DictionaryMessage::new("Bot Added"),
    );
    dict.messages.insert(
        "audit_log.member.unknown".to_string(),
        DictionaryMessage::new("Unknown Member Action"),
    );
    dict.messages.insert(
        "audit_log.member.pruned_count".to_string(),
        DictionaryMessage::new("{count} members pruned"),
    );
    dict.messages.insert(
        "audit_log.member.messages_deleted".to_string(),
        DictionaryMessage::new("Messages deleted: {days} days"),
    );
    dict.messages.insert(
        "audit_log.member.moved_to".to_string(),
        DictionaryMessage::new("Moved to {channel} ({count} members)"),
    );
    dict.messages.insert(
        "audit_log.member.disconnected_count".to_string(),
        DictionaryMessage::new("{count} members disconnected"),
    );
    dict.messages.insert(
        "audit_log.channel.create".to_string(),
        DictionaryMessage::new("Channel Created"),
    );
    dict.messages.insert(
        "audit_log.channel.update".to_string(),
        DictionaryMessage::new("Channel Updated"),
    );
    dict.messages.insert(
        "audit_log.channel.delete".to_string(),
        DictionaryMessage::new("Channel Deleted"),
    );
    dict.messages.insert(
        "audit_log.channel.unknown".to_string(),
        DictionaryMessage::new("Unknown Channel Action"),
    );
    dict.messages.insert(
        "audit_log.channel_overwrite.create".to_string(),
        DictionaryMessage::new("Permission Overwrite Created"),
    );
    dict.messages.insert(
        "audit_log.channel_overwrite.update".to_string(),
        DictionaryMessage::new("Permission Overwrite Updated"),
    );
    dict.messages.insert(
        "audit_log.channel_overwrite.delete".to_string(),
        DictionaryMessage::new("Permission Overwrite Deleted"),
    );
    dict.messages.insert(
        "audit_log.channel_overwrite.unknown".to_string(),
        DictionaryMessage::new("Unknown Permission Overwrite Action"),
    );
    dict.messages.insert(
        "audit_log.role.create".to_string(),
        DictionaryMessage::new("Role Created"),
    );
    dict.messages.insert(
        "audit_log.role.update".to_string(),
        DictionaryMessage::new("Role Updated"),
    );
    dict.messages.insert(
        "audit_log.role.delete".to_string(),
        DictionaryMessage::new("Role Deleted"),
    );
    dict.messages.insert(
        "audit_log.role.unknown".to_string(),
        DictionaryMessage::new("Unknown Role Action"),
    );
    dict.messages.insert(
        "audit_log.invite.create".to_string(),
        DictionaryMessage::new("Invite Created"),
    );
    dict.messages.insert(
        "audit_log.invite.update".to_string(),
        DictionaryMessage::new("Invite Updated"),
    );
    dict.messages.insert(
        "audit_log.invite.delete".to_string(),
        DictionaryMessage::new("Invite Deleted"),
    );
    dict.messages.insert(
        "audit_log.invite.unknown".to_string(),
        DictionaryMessage::new("Unknown Invite Action"),
    );
    dict.messages.insert(
        "audit_log.webhook.create".to_string(),
        DictionaryMessage::new("Webhook Created"),
    );
    dict.messages.insert(
        "audit_log.webhook.update".to_string(),
        DictionaryMessage::new("Webhook Updated"),
    );
    dict.messages.insert(
        "audit_log.webhook.delete".to_string(),
        DictionaryMessage::new("Webhook Deleted"),
    );
    dict.messages.insert(
        "audit_log.webhook.unknown".to_string(),
        DictionaryMessage::new("Unknown Webhook Action"),
    );
    dict.messages.insert(
        "audit_log.emoji.create".to_string(),
        DictionaryMessage::new("Emoji Created"),
    );
    dict.messages.insert(
        "audit_log.emoji.update".to_string(),
        DictionaryMessage::new("Emoji Updated"),
    );
    dict.messages.insert(
        "audit_log.emoji.delete".to_string(),
        DictionaryMessage::new("Emoji Deleted"),
    );
    dict.messages.insert(
        "audit_log.emoji.unknown".to_string(),
        DictionaryMessage::new("Unknown Emoji Action"),
    );
    dict.messages.insert(
        "audit_log.message.delete".to_string(),
        DictionaryMessage::new("Message Deleted"),
    );
    dict.messages.insert(
        "audit_log.message.bulk_delete".to_string(),
        DictionaryMessage::new("Messages Bulk Deleted"),
    );
    dict.messages.insert(
        "audit_log.message.pin".to_string(),
        DictionaryMessage::new("Message Pinned"),
    );
    dict.messages.insert(
        "audit_log.message.unpin".to_string(),
        DictionaryMessage::new("Message Unpinned"),
    );
    dict.messages.insert(
        "audit_log.message.unknown".to_string(),
        DictionaryMessage::new("Unknown Message Action"),
    );
    dict.messages.insert(
        "audit_log.guild.update".to_string(),
        DictionaryMessage::new("Server Updated"),
    );
    dict.messages.insert(
        "audit_log.integration.create".to_string(),
        DictionaryMessage::new("Integration Created"),
    );
    dict.messages.insert(
        "audit_log.integration.update".to_string(),
        DictionaryMessage::new("Integration Updated"),
    );
    dict.messages.insert(
        "audit_log.integration.delete".to_string(),
        DictionaryMessage::new("Integration Deleted"),
    );
    dict.messages.insert(
        "audit_log.integration.unknown".to_string(),
        DictionaryMessage::new("Unknown Integration Action"),
    );
    dict.messages.insert(
        "audit_log.stage_instance.create".to_string(),
        DictionaryMessage::new("Stage Instance Created"),
    );
    dict.messages.insert(
        "audit_log.stage_instance.update".to_string(),
        DictionaryMessage::new("Stage Instance Updated"),
    );
    dict.messages.insert(
        "audit_log.stage_instance.delete".to_string(),
        DictionaryMessage::new("Stage Instance Deleted"),
    );
    dict.messages.insert(
        "audit_log.stage_instance.unknown".to_string(),
        DictionaryMessage::new("Unknown Stage Instance Action"),
    );
    dict.messages.insert(
        "audit_log.sticker.create".to_string(),
        DictionaryMessage::new("Sticker Created"),
    );
    dict.messages.insert(
        "audit_log.sticker.update".to_string(),
        DictionaryMessage::new("Sticker Updated"),
    );
    dict.messages.insert(
        "audit_log.sticker.delete".to_string(),
        DictionaryMessage::new("Sticker Deleted"),
    );
    dict.messages.insert(
        "audit_log.sticker.unknown".to_string(),
        DictionaryMessage::new("Unknown Sticker Action"),
    );
    dict.messages.insert(
        "audit_log.scheduled_event.create".to_string(),
        DictionaryMessage::new("Scheduled Event Created"),
    );
    dict.messages.insert(
        "audit_log.scheduled_event.update".to_string(),
        DictionaryMessage::new("Scheduled Event Updated"),
    );
    dict.messages.insert(
        "audit_log.scheduled_event.delete".to_string(),
        DictionaryMessage::new("Scheduled Event Deleted"),
    );
    dict.messages.insert(
        "audit_log.scheduled_event.unknown".to_string(),
        DictionaryMessage::new("Unknown Scheduled Event Action"),
    );
    dict.messages.insert(
        "audit_log.thread.create".to_string(),
        DictionaryMessage::new("Thread Created"),
    );
    dict.messages.insert(
        "audit_log.thread.update".to_string(),
        DictionaryMessage::new("Thread Updated"),
    );
    dict.messages.insert(
        "audit_log.thread.delete".to_string(),
        DictionaryMessage::new("Thread Deleted"),
    );
    dict.messages.insert(
        "audit_log.thread.unknown".to_string(),
        DictionaryMessage::new("Unknown Thread Action"),
    );
    dict.messages.insert(
        "audit_log.automod.rule_create".to_string(),
        DictionaryMessage::new("AutoMod Rule Created"),
    );
    dict.messages.insert(
        "audit_log.automod.rule_update".to_string(),
        DictionaryMessage::new("AutoMod Rule Updated"),
    );
    dict.messages.insert(
        "audit_log.automod.rule_delete".to_string(),
        DictionaryMessage::new("AutoMod Rule Deleted"),
    );
    dict.messages.insert(
        "audit_log.automod.block_message".to_string(),
        DictionaryMessage::new("AutoMod Blocked Message"),
    );
    dict.messages.insert(
        "audit_log.automod.send_alert_message".to_string(),
        DictionaryMessage::new("AutoMod Sent Alert"),
    );
    dict.messages.insert(
        "audit_log.automod.user_communication_disabled".to_string(),
        DictionaryMessage::new("AutoMod Timed Out User"),
    );
    dict.messages.insert(
        "audit_log.automod.unknown".to_string(),
        DictionaryMessage::new("Unknown AutoMod Action"),
    );
    dict.messages.insert(
        "audit_log.creator_monetization.request_created".to_string(),
        DictionaryMessage::new("Monetization Request Created"),
    );
    dict.messages.insert(
        "audit_log.creator_monetization.terms_accepted".to_string(),
        DictionaryMessage::new("Monetization Terms Accepted"),
    );
    dict.messages.insert(
        "audit_log.creator_monetization.unknown".to_string(),
        DictionaryMessage::new("Unknown Monetization Action"),
    );
    dict.messages.insert(
        "audit_log.voice_channel_status.update".to_string(),
        DictionaryMessage::new("Voice Channel Status Updated"),
    );
    dict.messages.insert(
        "audit_log.voice_channel_status.delete".to_string(),
        DictionaryMessage::new("Voice Channel Status Deleted"),
    );
    dict.messages.insert(
        "audit_log.voice_channel_status.unknown".to_string(),
        DictionaryMessage::new("Unknown Voice Status Action"),
    );
    dict.messages.insert(
        "audit_log.change.afk_channel".to_string(),
        DictionaryMessage::new("AFK Channel"),
    );
    dict.messages.insert(
        "audit_log.change.afk_timeout".to_string(),
        DictionaryMessage::new("AFK Timeout"),
    );
    dict.messages.insert(
        "audit_log.change.permissions_allow".to_string(),
        DictionaryMessage::new("Permissions Allowed"),
    );
    dict.messages.insert(
        "audit_log.change.application".to_string(),
        DictionaryMessage::new("Application ID"),
    );
    dict.messages.insert(
        "audit_log.change.archived".to_string(),
        DictionaryMessage::new("Archived"),
    );
    dict.messages.insert(
        "audit_log.change.asset".to_string(),
        DictionaryMessage::new("Asset"),
    );
    dict.messages.insert(
        "audit_log.change.auto_archive_duration".to_string(),
        DictionaryMessage::new("Auto Archive Duration"),
    );
    dict.messages.insert(
        "audit_log.change.available".to_string(),
        DictionaryMessage::new("Available"),
    );
    dict.messages.insert(
        "audit_log.change.avatar".to_string(),
        DictionaryMessage::new("Avatar"),
    );
    dict.messages.insert(
        "audit_log.change.banner".to_string(),
        DictionaryMessage::new("Banner"),
    );
    dict.messages.insert(
        "audit_log.change.bitrate".to_string(),
        DictionaryMessage::new("Bitrate"),
    );
    dict.messages.insert(
        "audit_log.change.channel".to_string(),
        DictionaryMessage::new("Channel"),
    );
    dict.messages.insert(
        "audit_log.change.invite_code".to_string(),
        DictionaryMessage::new("Invite Code"),
    );
    dict.messages.insert(
        "audit_log.change.color".to_string(),
        DictionaryMessage::new("Color"),
    );
    dict.messages.insert(
        "audit_log.change.timeout".to_string(),
        DictionaryMessage::new("Timeout"),
    );
    dict.messages.insert(
        "audit_log.change.deaf".to_string(),
        DictionaryMessage::new("Deafened"),
    );
    dict.messages.insert(
        "audit_log.change.default_auto_archive".to_string(),
        DictionaryMessage::new("Default Auto Archive"),
    );
    dict.messages.insert(
        "audit_log.change.default_notifications".to_string(),
        DictionaryMessage::new("Default Notifications"),
    );
    dict.messages.insert(
        "audit_log.change.permissions_deny".to_string(),
        DictionaryMessage::new("Permissions Denied"),
    );
    dict.messages.insert(
        "audit_log.change.description".to_string(),
        DictionaryMessage::new("Description"),
    );
    dict.messages.insert(
        "audit_log.change.discovery_splash".to_string(),
        DictionaryMessage::new("Discovery Splash"),
    );
    dict.messages.insert(
        "audit_log.change.enable_emoticons".to_string(),
        DictionaryMessage::new("Enable Emoticons"),
    );
    dict.messages.insert(
        "audit_log.change.entity_type".to_string(),
        DictionaryMessage::new("Entity Type"),
    );
    dict.messages.insert(
        "audit_log.change.expire_behavior".to_string(),
        DictionaryMessage::new("Expire Behavior"),
    );
    dict.messages.insert(
        "audit_log.change.expire_grace_period".to_string(),
        DictionaryMessage::new("Expire Grace Period"),
    );
    dict.messages.insert(
        "audit_log.change.explicit_content_filter".to_string(),
        DictionaryMessage::new("Explicit Content Filter"),
    );
    dict.messages.insert(
        "audit_log.change.format_type".to_string(),
        DictionaryMessage::new("Format Type"),
    );
    dict.messages.insert(
        "audit_log.change.guild".to_string(),
        DictionaryMessage::new("Server ID"),
    );
    dict.messages.insert(
        "audit_log.change.hoist".to_string(),
        DictionaryMessage::new("Hoisted"),
    );
    dict.messages.insert(
        "audit_log.change.icon".to_string(),
        DictionaryMessage::new("Icon"),
    );
    dict.messages.insert(
        "audit_log.change.id".to_string(),
        DictionaryMessage::new("ID"),
    );
    dict.messages.insert(
        "audit_log.change.image".to_string(),
        DictionaryMessage::new("Image"),
    );
    dict.messages.insert(
        "audit_log.change.invitable".to_string(),
        DictionaryMessage::new("Invitable"),
    );
    dict.messages.insert(
        "audit_log.change.inviter".to_string(),
        DictionaryMessage::new("Inviter"),
    );
    dict.messages.insert(
        "audit_log.change.location".to_string(),
        DictionaryMessage::new("Location"),
    );
    dict.messages.insert(
        "audit_log.change.locked".to_string(),
        DictionaryMessage::new("Locked"),
    );
    dict.messages.insert(
        "audit_log.change.max_age".to_string(),
        DictionaryMessage::new("Max Age"),
    );
    dict.messages.insert(
        "audit_log.change.max_uses".to_string(),
        DictionaryMessage::new("Max Uses"),
    );
    dict.messages.insert(
        "audit_log.change.mentionable".to_string(),
        DictionaryMessage::new("Mentionable"),
    );
    dict.messages.insert(
        "audit_log.change.mfa_level".to_string(),
        DictionaryMessage::new("MFA Level"),
    );
    dict.messages.insert(
        "audit_log.change.mute".to_string(),
        DictionaryMessage::new("Muted"),
    );
    dict.messages.insert(
        "audit_log.change.name".to_string(),
        DictionaryMessage::new("Name"),
    );
    dict.messages.insert(
        "audit_log.change.nickname".to_string(),
        DictionaryMessage::new("Nickname"),
    );
    dict.messages.insert(
        "audit_log.change.nsfw".to_string(),
        DictionaryMessage::new("NSFW"),
    );
    dict.messages.insert(
        "audit_log.change.owner".to_string(),
        DictionaryMessage::new("Owner"),
    );
    dict.messages.insert(
        "audit_log.change.permission_overwrites".to_string(),
        DictionaryMessage::new("Permission Overwrites"),
    );
    dict.messages.insert(
        "audit_log.change.permissions".to_string(),
        DictionaryMessage::new("Permissions"),
    );
    dict.messages.insert(
        "audit_log.change.position".to_string(),
        DictionaryMessage::new("Position"),
    );
    dict.messages.insert(
        "audit_log.change.preferred_locale".to_string(),
        DictionaryMessage::new("Preferred Locale"),
    );
    dict.messages.insert(
        "audit_log.change.privacy_level".to_string(),
        DictionaryMessage::new("Privacy Level"),
    );
    dict.messages.insert(
        "audit_log.change.prune_delete_days".to_string(),
        DictionaryMessage::new("Prune Delete Days"),
    );
    dict.messages.insert(
        "audit_log.change.public_updates_channel".to_string(),
        DictionaryMessage::new("Public Updates Channel"),
    );
    dict.messages.insert(
        "audit_log.change.slowmode".to_string(),
        DictionaryMessage::new("Slowmode"),
    );
    dict.messages.insert(
        "audit_log.change.region".to_string(),
        DictionaryMessage::new("Region"),
    );
    dict.messages.insert(
        "audit_log.change.roles_added".to_string(),
        DictionaryMessage::new("Roles Added"),
    );
    dict.messages.insert(
        "audit_log.change.roles_removed".to_string(),
        DictionaryMessage::new("Roles Removed"),
    );
    dict.messages.insert(
        "audit_log.change.rules_channel".to_string(),
        DictionaryMessage::new("Rules Channel"),
    );
    dict.messages.insert(
        "audit_log.change.splash".to_string(),
        DictionaryMessage::new("Splash"),
    );
    dict.messages.insert(
        "audit_log.change.status".to_string(),
        DictionaryMessage::new("Status"),
    );
    dict.messages.insert(
        "audit_log.change.system_channel".to_string(),
        DictionaryMessage::new("System Channel"),
    );
    dict.messages.insert(
        "audit_log.change.tags".to_string(),
        DictionaryMessage::new("Tags"),
    );
    dict.messages.insert(
        "audit_log.change.temporary".to_string(),
        DictionaryMessage::new("Temporary"),
    );
    dict.messages.insert(
        "audit_log.change.topic".to_string(),
        DictionaryMessage::new("Topic"),
    );
    dict.messages.insert(
        "audit_log.change.type".to_string(),
        DictionaryMessage::new("Type"),
    );
    dict.messages.insert(
        "audit_log.change.unicode_emoji".to_string(),
        DictionaryMessage::new("Unicode Emoji"),
    );
    dict.messages.insert(
        "audit_log.change.user_limit".to_string(),
        DictionaryMessage::new("User Limit"),
    );
    dict.messages.insert(
        "audit_log.change.uses".to_string(),
        DictionaryMessage::new("Uses"),
    );
    dict.messages.insert(
        "audit_log.change.vanity_url".to_string(),
        DictionaryMessage::new("Vanity URL"),
    );
    dict.messages.insert(
        "audit_log.change.verification_level".to_string(),
        DictionaryMessage::new("Verification Level"),
    );
    dict.messages.insert(
        "audit_log.change.widget_channel".to_string(),
        DictionaryMessage::new("Widget Channel"),
    );
    dict.messages.insert(
        "audit_log.change.widget_enabled".to_string(),
        DictionaryMessage::new("Widget Enabled"),
    );
    dict.messages.insert(
        "audit_log.change.system_channel_flags".to_string(),
        DictionaryMessage::new("System Channel Flags"),
    );
    dict.messages.insert(
        "slash_command.status_command_description".to_string(),
        DictionaryMessage::new("Change the bot's status (online, idle, dnd, invisible)."),
    );
    dict.messages.insert(
        "slash_command.mode_arg_description".to_string(),
        DictionaryMessage::new("The status mode to set"),
    );
    dict.messages.insert(
        "slash_command.online_status_mode".to_string(),
        DictionaryMessage::new("Online"),
    );
    dict.messages.insert(
        "slash_command.idle_status_mode".to_string(),
        DictionaryMessage::new("Idle"),
    );
    dict.messages.insert(
        "slash_command.do_not_disturb_status_mode".to_string(),
        DictionaryMessage::new("Do not disturb"),
    );
    dict.messages.insert(
        "status.status_online".to_string(),
        DictionaryMessage::new("The bot is now online."),
    );
    dict.messages.insert(
        "status.status_idle".to_string(),
        DictionaryMessage::new("The bot is now idle."),
    );
    dict.messages.insert(
        "status.status_dnd".to_string(),
        DictionaryMessage::new("The bot is now in `Do Not Disturb` mode."),
    );
    dict.messages.insert(
        "status.status_invisible".to_string(),
        DictionaryMessage::new("The bot is now invisible."),
    );
    dict.messages.insert(
        "status.status_maintenance".to_string(),
        DictionaryMessage::new("The bot is now in maintenance mode."),
    );
    dict.messages.insert(
        "status.maintenance_mode_active_user".to_string(),
        DictionaryMessage::new("🔧 The support system is currently undergoing maintenance. Your message could not be processed. Please try again later."),
    );
    dict.messages.insert(
        "status.maintenance_activity".to_string(),
        DictionaryMessage::new("🔧 Maintenance in progress"),
    );
    dict.messages.insert(
        "category.prompt_title".to_string(),
        DictionaryMessage::new("Choose a category"),
    );
    dict.messages.insert(
        "category.prompt_message".to_string(),
        DictionaryMessage::new("Please choose a category for your ticket. If you don't choose within {timeout_minutes} minutes, your ticket will be created in the default inbox."),
    );
    dict.messages.insert(
        "category.default_button_label".to_string(),
        DictionaryMessage::new("General"),
    );
    dict.messages.insert(
        "category.selection_expired".to_string(),
        DictionaryMessage::new(
            "Selection window expired, your ticket was created in the default inbox.",
        ),
    );
    dict.messages.insert(
        "category.ticket_opened_in".to_string(),
        DictionaryMessage::new("Your ticket has been opened in **{category}**."),
    );
    dict.messages.insert(
        "category.invalid_emoji".to_string(),
        DictionaryMessage::new("Invalid emoji."),
    );
    dict.messages.insert(
        "category.created".to_string(),
        DictionaryMessage::new("Category **{name}** created."),
    );
    dict.messages.insert(
        "category.deleted".to_string(),
        DictionaryMessage::new("Category **{name}** deleted."),
    );
    dict.messages.insert(
        "category.renamed".to_string(),
        DictionaryMessage::new("Category renamed to **{name}**."),
    );
    dict.messages.insert(
        "category.moved".to_string(),
        DictionaryMessage::new("Category **{name}** moved to position {position}."),
    );
    dict.messages.insert(
        "category.timeout_updated".to_string(),
        DictionaryMessage::new("Selection timeout set to {seconds} seconds."),
    );
    dict.messages.insert(
        "category.feature_enabled".to_string(),
        DictionaryMessage::new("Category selection feature enabled."),
    );
    dict.messages.insert(
        "category.feature_disabled".to_string(),
        DictionaryMessage::new("Category selection feature disabled."),
    );
    dict.messages.insert(
        "category.enabled_one".to_string(),
        DictionaryMessage::new("Category **{name}** enabled."),
    );
    dict.messages.insert(
        "category.disabled_one".to_string(),
        DictionaryMessage::new("Category **{name}** disabled."),
    );
    dict.messages.insert(
        "category.list_header".to_string(),
        DictionaryMessage::new("Ticket categories"),
    );
    dict.messages.insert(
        "category.list_empty".to_string(),
        DictionaryMessage::new("No categories defined."),
    );
    dict.messages.insert(
        "category.list_item".to_string(),
        DictionaryMessage::new("`{position}` {emoji} **{name}** — {state}"),
    );
    dict.messages.insert(
        "category.state_enabled".to_string(),
        DictionaryMessage::new("enabled"),
    );
    dict.messages.insert(
        "category.state_disabled".to_string(),
        DictionaryMessage::new("disabled"),
    );
    dict.messages.insert(
        "category.role_added".to_string(),
        DictionaryMessage::new("Linked {role} to category **{name}**."),
    );
    dict.messages.insert(
        "category.role_already_linked".to_string(),
        DictionaryMessage::new("{role} is already linked to category **{name}**."),
    );
    dict.messages.insert(
        "category.role_removed".to_string(),
        DictionaryMessage::new("Unlinked {role} from category **{name}**."),
    );
    dict.messages.insert(
        "category.role_not_linked".to_string(),
        DictionaryMessage::new("{role} is not linked to category **{name}**."),
    );
    dict.messages.insert(
        "category.roles_list".to_string(),
        DictionaryMessage::new("Roles linked to **{name}**: {roles}"),
    );
    dict.messages.insert(
        "category.roles_list_empty".to_string(),
        DictionaryMessage::new("No roles linked to category **{name}**."),
    );
    dict.messages.insert(
        "category.roles_cleared".to_string(),
        DictionaryMessage::new("Cleared {count} role link(s) from category **{name}**."),
    );
}
