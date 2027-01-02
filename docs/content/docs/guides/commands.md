---
title: Commands Reference
description: Every Rustmail slash and text command with its syntax. Reply to tickets, close them, use snippets, set reminders, manage categories and staff.
---

Rustmail provides both slash commands and text commands. Text commands use a configurable prefix (default: `!`).

---

## Command Types

| Type  | Example        | Description                                       |
|-------|----------------|---------------------------------------------------|
| Slash | `/reply hello` | Discord's native slash commands with autocomplete |
| Text  | `!reply hello` | Traditional prefix-based commands                 |

Both types offer identical functionality. Slash commands provide better discoverability and parameter hints, while text commands may be faster for experienced users.

---

## General Commands

### help

List every command, or explain one of them: what it does, how to type it, an example and its arguments. A command typed wrongly is answered with the same usage and an example.

| Slash             | Text              |
|-------------------|-------------------|
| `/help [command]` | `!help [command]` |

**Parameters:**
- `command` - Optional: show the help of one command

### ping

Check bot responsiveness.

| Slash   | Text    |
|---------|---------|
| `/ping` | `!ping` |

### version

Show the Rustmail version currently running, along with a link to the source repository.

| Slash      | Text               | Context menu                          |
|------------|--------------------|---------------------------------------|
| `/version` | `!version` / `!v`  | Right-click a user → Apps → `version` |

New releases are not announced here: when the update check is enabled (see
[`[updates]`](../reference/configuration.md#updates-section)), a new version is announced once in the logs channel and
shown as a banner in the web panel.

---

## Ticket Management

### category

Manage ticket categories that users can select to direct their requests.

| Slash | Text |
|-------|------|
| `/category <subcommand>` | `!category <subcommand>` |

**Subcommands:**
- `create` - Create a new category
- `list` - List all configured categories
- `rename` - Rename an existing category
- `move` - Change the position of a category
- `delete` / `remove` - Delete a category
- `enable` / `disable` - Enable or disable a specific category
- `on` / `off` - Enable or disable the entire category selection feature
- `timeout` - Set the time limit (in seconds) users have to select a category before defaulting

### new_thread

Create a new ticket for a user. Use when you need to initiate contact.

| Slash                   | Text                    |
|-------------------------|-------------------------|
| `/new_thread <user_id>` | `!new_thread <user_id>` |

Aliases: `!new_thread`, `!nt`

**Parameters:**
- `user_id` - The Discord user to create a ticket for (text: ID or mention)

### close

Close the current ticket.

| Slash                                          | Text                                          |
|------------------------------------------------|-----------------------------------------------|
| `/close [time_before_close] [silent] [cancel]` | `!close [time] [-s\|--silent] [-c\|--cancel]` |

Aliases: `!close`, `!c`

**Parameters:**
- `time` / `time_before_close` - Schedule closure after duration (e.g., `1h`, `30m`, `2d`). An invalid duration is rejected instead of closing immediately.
- `silent` - Close without notifying the user
- `cancel` - Cancel a scheduled closure (takes precedence over a duration)

Closing immediately while a closure is scheduled is refused: cancel it first, or give a new duration to replace it.

**Examples:**
```
/close                         # Close immediately
/close time_before_close:2h    # Close in 2 hours
/close silent:true             # Close without notification
/close cancel:true             # Cancel scheduled closure

!close                         # Close immediately
!close 2h                      # Close in 2 hours
!close -s                      # Close silently
!close cancel                  # Cancel scheduled closure
```

### force_close

Close an orphaned ticket when the user has left the server.

| Slash          | Text           |
|----------------|----------------|
| `/force_close` | `!force_close` |

### move

Move a ticket to a different category.

| Slash              | Text                    |
|--------------------|-------------------------|
| `/move <category>` | `!move <category_name>` |

Aliases: `!move`, `!mv`

**Parameters:**
- `category` - Target Discord category (text: its name)

### recover

Manually trigger message recovery. Rustmail automatically recovers messages sent while the bot was offline, but you can force a recovery check with this command.

| Slash      | Text       |
|------------|------------|
| `/recover` | `!recover` |

---

## Messaging

### reply

Send a message to the ticket user.

| Slash                                                  | Text               |
|--------------------------------------------------------|--------------------|
| `/reply [message] [snippet] [attachment] [anonymous]`  | `!reply <message>` |

Aliases: `!reply`, `!r`

**Parameters:**
- `message` - Message text
- `snippet` - Key of a snippet to send instead of `message` (text: `!reply {{key}}`)
- `attachment` - Optional file attachment
- `anonymous` - Send without revealing staff identity to the user (staff still see who sent it in the ticket)

A message, a snippet or an attachment is required. For text commands, attach files using Discord's upload feature. For anonymous replies, use `!anonreply`.

### anonreply

Send an anonymous reply (text command only).

| Text                   |
|------------------------|
| `!anonreply <message>` |

Aliases: `!anonreply`, `!ar`

Equivalent to `/reply anonymous:true`; accepts snippets (`!ar {{key}}`) and attachments like `!reply`.

### edit

Edit a previous message you sent.

| Slash                          | Text                           |
|--------------------------------|--------------------------------|
| `/edit <message_id> <message>` | `!edit <message_id> <message>` |

Aliases: `!edit`, `!e`

**Parameters:**
- `message_id` - Rustmail message ID (shown in message footer)
- `message` - Updated message text

### delete

Delete a message you sent.

| Slash                  | Text                   |
|------------------------|------------------------|
| `/delete <message_id>` | `!delete <message_id>` |

**Parameters:**
- `message_id` - Rustmail message ID (shown in message footer)

---

## Staff Management

### addmod

Grant a staff member, or every member of a role, access to the current ticket.

| Slash              | Text               |
|--------------------|--------------------|
| `/addmod <target>` | `!addmod <target>` |

Aliases: `!addmod`, `!am`

**Parameters:**
- `target` - Staff member or role to add (text: ID or mention)

### delmod

Remove the access of a staff member, or of every member of a role, to the current ticket.

| Slash              | Text               |
|--------------------|--------------------|
| `/delmod <target>` | `!delmod <target>` |

Aliases: `!delmod`, `!dm`

**Parameters:**
- `target` - Staff member or role to remove (text: ID or mention)

### take

Assign yourself to the ticket (claim ownership).

| Slash   | Text    |
|---------|---------|
| `/take` | `!take` |

### release

Release your assignment from the ticket.

| Slash      | Text       |
|------------|------------|
| `/release` | `!release` |

---

## Reminders

### remind

Set a reminder for the current ticket. Reminders can target yourself or specific roles.

| Slash                                    | Text                                        |
|------------------------------------------|---------------------------------------------|
| `/remind <time> <content> [roles]`       | `!remind <time> [@roles] [content]`         |

Aliases: `!remind`, `!rem`

**Parameters:**
- `time` - When to trigger in HH:MM format (e.g., `14:30`, `09:00`)
- `content` - Reminder message
- `roles` - Optional: roles to ping when the reminder triggers

**Examples:**
```
/remind time:14:30 content:Follow up with user
/remind time:09:00 content:Team meeting roles:@dev,@mod

!rem 14:30 Follow up with user
!rem 14:30 @dev @mod Team meeting
!rem 09:00 @support Check ticket status
```

**Notes:**
- If the specified time has already passed today, the reminder will be scheduled for tomorrow
- When targeting roles, only members who are subscribed to that role's reminders will be pinged
- You can use Discord role mentions or `@rolename` syntax in text commands

### unremind

Cancel a scheduled reminder.

| Slash            | Text                      |
|------------------|---------------------------|
| `/unremind <id>` | `!unremind <id>`          |

Aliases: `!unremind`, `!urem`

**Parameters:**
- `id` - ID of the reminder to cancel (a positive whole number)

### reminder_subscription

Manage your role-based reminder subscriptions. By default, you receive pings for all roles you have. Use this to opt out of specific role reminders.

| Slash                                           | Text                            |
|-------------------------------------------------|---------------------------------|
| `/reminder_subscription <action> <role>`        | `!rem subscribe <role>`         |
|                                                 | `!rem unsubscribe <role>`       |

**Parameters:**
- `action` - Either `subscribe` or `unsubscribe`
- `role` - The role to manage subscription for

**Requirements:**
- You must have the role to modify your subscription for it

**Examples:**
```
/reminder_subscription action:unsubscribe role:@dev
/reminder_subscription action:subscribe role:@support

!rem unsubscribe dev
!rem subscribe @support
```

---

## Alerts

### alert

Get notified when the ticket receives a new message.

| Slash             | Text              |
|-------------------|-------------------|
| `/alert [cancel]` | `!alert [cancel]` |

**Parameters:**
- `cancel` - Remove an existing alert

---

## Information

### id

Display the ticket user's Discord ID.

| Slash | Text  |
|-------|-------|
| `/id` | `!id` |

### logs

View ticket history and logs.

| Slash        | Text         |
|--------------|--------------|
| `/logs [id]` | `!logs [id]` |

**Parameters:**
- `id` - Optional: user whose history to show (text: ID or mention). Defaults to the user of the current ticket.

### status

Change the bot's status.

| Slash            | Text             |
|------------------|------------------|
| `/status <mode>` | `!status <mode>` |

**Parameters:**
- `mode` - `online`, `idle`, `dnd`, `invisible` or `maintenance`

---

## Snippets

Snippets are saved responses that can be quickly inserted.

### snippet

Use and manage saved snippets.

| Slash                             | Text                              |
|-----------------------------------|-----------------------------------|
| `/snippet use <key>`              | `!snippet <key>`                  |
| `/snippet list`                   | `!snippet list`                   |
| `/snippet show <key>`             | `!snippet show <key>`             |
| `/snippet create <key> <content>` | `!snippet create <key> <content>` |
| `/snippet edit <key> <content>`   | `!snippet edit <key> <content>`   |
| `/snippet delete <key>`           | `!snippet delete <key>`           |

Aliases: `!snippet`, `!s`

**Parameters:**
- `key` - Snippet name: letters, digits, `_` and `-`
- `content` - Snippet text, up to 4000 characters

---

## Time Format Reference

For commands accepting time durations:

| Unit | Example | Description |
|------|---------|-------------|
| `s`  | `30s`   | Seconds     |
| `m`  | `15m`   | Minutes     |
| `h`  | `2h`    | Hours       |
| `d`  | `1d`    | Days        |

Combinations are supported: `1d12h` = 1 day and 12 hours.

---

## Command Permissions

Commands (text and slash) are reserved to staff:

- **Dual-server mode**: commands only work in the staff server. Slash commands are not registered in the community
  server, and text commands sent there are ignored. The one exception is the *New Thread* user context menu
  (right-click a member → Apps), which is available in the community server too, but only for members of the staff
  server. Its reply there is ephemeral ("Only you can see this"), so community members see nothing of it.
- **Single-server mode**: staff are the members who can see the inbox category (`inbox_category_id`), which is also
  who can see the tickets. Other members are ignored by text commands and get a "permission denied" reply to slash
  commands. To also hide slash commands from them, restrict the bot's commands in *Server Settings → Integrations*.
- Super admins (`panel_super_admin_users` / `panel_super_admin_roles` in `config.toml`) always count as staff.
- Additional panel permissions can be configured through the panel
