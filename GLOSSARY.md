# Rustmail

Discord modmail bot: users DM the bot, staff answer from a private channel in the staff guild.

## Language

### Tickets

**Ticket**:
A conversation between one User and Staff. While it is open, it has a channel in the staff guild.
_Avoid_: thread (the DB/code name, kept for now), conversation, case

**User**:
The person a Ticket is with.
_Avoid_: member, owner, recipient

**Staff reply**:
A message Staff send to the User from the Ticket.

**Anonymous reply**:
A Staff reply that hides its author from the User, but not from Staff.

**Internal message**:
A message Staff write in the Ticket's channel, which the User never sees.
_Avoid_: note, comment

**Transcript**:
The recorded messages of a Ticket.
_Avoid_: logs

**Snippet**:
A saved text that Staff send by its key.
_Avoid_: template, canned response, macro

**Reminder**:
A ping in a Ticket at a set time, for its author or for the members of chosen roles.
_Avoid_: alert

**Reminder subscription**:
Whether a member gets the Reminders aimed at one of their roles. On by default.

**Alert**:
A one-time ping to a staff member when the User next writes in the Ticket.
_Avoid_: reminder, notification

### Categories

**Category**:
A topic that Staff define and a User picks when opening a Ticket. It decides where the Ticket opens and which roles are pinged.
_Avoid_: ticket type, tag, department

**Discord category**:
A group of channels in the staff guild. Every open Ticket sits in one.
_Avoid_: category on its own

**Inbox category**:
The Discord category for Tickets opened without a Category.

### Closure

**Closure**:
The end of a Ticket. Its channel goes away and its Transcript is kept.
_Avoid_: deletion, archiving

**Scheduled closure**:
A Closure that Staff planned for later.

**Silent closure**:
A Closure the User isn't told about.

**Inactivity closure**:
A Closure triggered by a Ticket staying quiet for too long.
_Avoid_: scheduled closure

**Orphaned ticket**:
An open Ticket whose User has left the community guild. Staff can't reach the User until they come back.

### Commands

**Command**:
Something built into Rustmail that Staff can run, written once and available from one or both Surfaces.
_Avoid_: action, slash command / text command (those are surfaces), handler

**Surface**:
How a command is run: slash (including user/message context menus) or text (the configured prefix, e.g. `!close`).
_Avoid_: mode, type

**Invocation**:
A single run of a Command: who ran it, where, and how to answer them on the surface they used.
_Avoid_: context (clashes with serenity's `Context`), request

**Alias**:
An extra text name for a Command (`!c` for `close`). Slash commands have no aliases.

### Notices

**Notice**:
A message Rustmail writes itself to say what happened or what to do. The welcome and close texts are the server owner's own words, not Notices.
_Avoid_: system message, notification, alert

**Confirmation**:
A Notice that says what was asked for is done.
_Avoid_: success message

**Information**:
A Notice that reports something nobody here asked for, or that answers a question.

**Warning**:
A Notice about something that worked only partly, or that needs attention.
_Avoid_: alert

**Usage error**:
A Notice that says a Command was typed wrong, or a value asked by an Action was filled in wrong, what was expected, and how to write it.
_Avoid_: invalid input, syntax error

**Refusal**:
A Notice that says a request was understood but isn't possible, and why.
_Avoid_: error on its own

**Unexpected error**:
A Notice that says Rustmail failed, without the cause.
_Avoid_: internal error, unknown error

**Reference code**:
A short code made for an Unexpected error, which leads to its cause in the application logs.
_Avoid_: error code, error id

### Actions

**External system**:
A system outside Rustmail that Actions act on.
_Avoid_: integration, service

**Connection**:
How Rustmail reaches one External system: its address, authentication and settings.
_Avoid_: integration, webhook

**Action**:
Something the server owner defines, which sends a request to an External system about one User.
_Avoid_: custom command, macro

**Trigger**:
A way to start an Action: a command, a button, a context menu, a ticket event or the panel.
_Avoid_: surface (Commands only)

**Run**:
One execution of an Action, whatever its Trigger.
_Avoid_: invocation (Commands only), call

**Secret**:
A value a Connection needs and that Rustmail never shows again once saved.
_Avoid_: token, key

### People and access

**Staff guild / community guild**:
In dual mode, staff work in the staff guild and users are members of the community guild; in single mode both are the same guild.

**Staff**:
The people allowed to run Commands: in dual mode the members of the staff guild, in single mode the members who can see the Inbox category, and always the Super admins.
_Avoid_: mod, moderator, support agent

**Super admin**:
A user or role listed as such in the configuration.

**Bot admin**:
A Super admin, the owner of the staff guild, or a member with Discord's Administrator permission there.

**Ticket access**:
One person's right to see and write in a single Ticket's channel, given with `addmod` and taken away with `delmod`.
_Avoid_: add staff, add mod

**Panel permission**:
A right to use one part of the panel, granted to a Discord user or role.

**API key permission**:
A right granted to an API key, which external tools use to call the API.
_Avoid_: panel permission

## Relationships

- A **User** has at most one open **Ticket**.
- A **Ticket** opens in the **Discord category** of its **Category**, or in the **Inbox category** if it has none.
- A **Ticket** keeps its **Category** for good. Moving it only changes its **Discord category**.
- A **Ticket** has at most one **Scheduled closure**. A new one replaces it, and the **User**'s next message cancels it.
- When a **User** leaves the community guild, their **Ticket** gets a **Closure** if `close_on_leave` is on. Otherwise it becomes an **Orphaned ticket**, which **Staff** can close themselves.
- A **Reminder** or an **Alert** belongs to one **Ticket** and ends with its **Closure**.
- A **Snippet** sent from a **Ticket** is a **Staff reply**.
- **Ticket access** doesn't make someone **Staff**. Whether given or taken away, it stays that way when the **Ticket** moves.
- Being **Staff** gives no **Panel permission**, and a **Panel permission** doesn't make someone **Staff**. **Bot admins** have every **Panel permission**.
- A **Command** is available on one or both **Surfaces**; on text it answers to its name and its **Aliases**.
- Each **Invocation** runs one **Command** from one **Surface**.
- Most Commands act on the **Ticket** whose channel they're run in.
- A **Notice** is of exactly one kind: **Confirmation**, **Information**, **Warning**, **Usage error**, **Refusal** or **Unexpected error**.
- Each **Unexpected error** has its own **Reference code**. A **Warning** that reports the problem to Staff can repeat it.
- A **Usage error**, a **Refusal** or an **Unexpected error** is meant only for the person who caused it.
- An **Action** goes through one **Connection**. A **Connection** can serve many **Actions**.
- An **Action** has one or more **Triggers**. One that Staff start by typing a command is still an **Action**, not a **Command**.
- An **Action** needs a **Ticket**, unless it is defined to need only a **User**.
- Each **Run** is started by one **Staff** member, by the **User** in their DMs, or by a ticket event with nobody behind it.
- A **User** can only run the **Actions** marked for Users, and only about themselves.
- A **Run** never starts another **Run** by itself: its result can only offer a next **Action**.
- An **Action**'s own rules can only narrow who among **Staff** may run it.
- An **External system** never starts a **Run** directly. It can open a **Ticket** or post in one.

## Flagged ambiguities

- "thread" means a **Ticket** in code and DB (`threads`, `fetch_thread`), but also a Discord thread in serenity. Prefer **Ticket** in docs, issues and new names.
- "category" means a **Category** in `ticket_categories` and `/category`, but a **Discord category** in `threads.category_id`, `/move` and the panel's statistics and ticket filter. Always write **Discord category** in full.
- "owner" means the **User** in `thread_status.owner_id`, not the staff member who took the Ticket.
- "logs" means a User's past Tickets in `/logs`, and the channel for bot and Discord events in `logs_channel_id`. For a Ticket's messages, say **Transcript**.
