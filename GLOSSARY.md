# Rustmail

Discord modmail bot: users DM the bot, staff answer from a private channel in the staff guild.

## Language

**Ticket**:
A conversation between one user and the staff, backed by a channel in the staff guild and a `threads` row.
_Avoid_: thread (the DB/code name, kept for now), conversation, case

**Command**:
One action staff can run, written once and available from one or both surfaces.
_Avoid_: slash command / text command (those are surfaces), handler

**Surface**:
How a command is run: slash (including user/message context menus) or text (the configured prefix, e.g. `!close`).
_Avoid_: mode, type

**Invocation**:
A single run of a Command: who ran it, where, and how to answer them on the surface they used.
_Avoid_: context (clashes with serenity's `Context`), request

**Alias**:
An extra text name for a Command (`!c` for `close`). Slash commands have no aliases.

**Staff guild / community guild**:
In dual mode, staff work in the staff guild and users are members of the community guild; in single mode both are the same guild.

## Relationships

- A **Command** is available on one or both **Surfaces**; on text it answers to its name and its **Aliases**.
- Each **Invocation** runs one **Command** from one **Surface**.
- Most Commands act on the **Ticket** whose channel they're run in.

## Flagged ambiguities

- "thread" means a **Ticket** in code and DB (`threads`, `fetch_thread`), but also a Discord thread in serenity. Prefer **Ticket** in docs, issues and new names.
