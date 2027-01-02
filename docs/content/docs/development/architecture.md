---
title: Architecture Overview
description: How the Rustmail Discord bot is built in Rust. Workspace crates, gateway events, command system, API, SQLite layer and background tasks.
---

This document describes the technical architecture of Rustmail.

---

## Project Structure

Rustmail is a Rust workspace with three crates:

```
rustmail/
├── crates/
│   ├── rustmail/       # Main bot application
│   ├── rustmail_panel/ # Web panel (Yew/WASM)
│   └── rustmail_types/ # Shared type definitions
├── migrations/         # SQLite migrations
├── .sqlx/              # SQLx offline query metadata
├── docs/               # Documentation
├── Cargo.toml          # Workspace manifest
└── Dockerfile
```

---

## Crates

### rustmail (Main Bot)

The core Discord bot application.

**Key dependencies:**
- `serenity` - Discord API client
- `sqlx` - Async SQLite database
- `axum` - HTTP server for panel/API
- `tokio` - Async runtime

**Structure:**
```
crates/rustmail/src/
├── main.rs              # Entry point
├── bot.rs               # Bot startup and lifecycle
├── config.rs            # Configuration loading
├── api/                 # REST API
│   ├── handler/         # Request handlers
│   ├── middleware/      # Authentication and permission checks
│   ├── routes/          # Route definitions
│   └── router.rs        # Route composition
├── commands/            # Discord commands
├── db/                  # Database operations
├── errors/              # Error types, and what each one says on Discord
├── features/            # Optional interactive messages (polls)
├── handlers/            # Discord event handlers
├── i18n/                # Internationalization
├── modules/             # Background tasks and ticket logic
├── notices/             # The kinds of messages the bot writes, and their look
├── panel_commands/      # Requests from the API to the running bot
├── prelude/             # Common imports
├── setup/               # Setup wizard server
├── types/               # Shared internal types
└── utils/               # Utility functions
```

### rustmail_panel (Web UI)

Single-page application built with Yew framework, compiled to WebAssembly.

**Key dependencies:**
- `yew` - Rust/WASM framework
- `yew-router` - Client-side routing
- `wasm-bindgen` - JavaScript interop

**Structure:**
```
crates/rustmail_panel/src/
├── main.rs              # App entry point and root component
├── router.rs            # Client-side routes
├── components/          # UI components
├── pages/               # Page components
├── hooks.rs             # Shared Yew hooks
├── types.rs             # Client types
├── i18n/                # Translations
└── utils/               # Client utilities
```

### rustmail_types (Shared Types)

Type definitions shared between crates.

```
crates/rustmail_types/src/
├── lib.rs
├── setup.rs             # Setup wizard types
├── api/                 # API types
│   └── panel_permissions.rs
└── config/              # Configuration types
    ├── bot.rs
    ├── commands.rs
    ├── error_handling.rs
    ├── languages.rs
    ├── logs.rs
    ├── notifications.rs
    ├── reminders.rs
    ├── threads.rs
    └── updates.rs
```

---

## Runtime Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      Rustmail Process                        │
│                                                             │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐  │
│  │   Discord    │    │    Axum      │    │   SQLite     │  │
│  │   Gateway    │    │   Server     │    │   Database   │  │
│  │   (Serenity) │    │   (API)      │    │   (SQLx)     │  │
│  └──────┬───────┘    └──────┬───────┘    └──────┬───────┘  │
│         │                   │                   │          │
│         └─────────┬─────────┴─────────┬─────────┘          │
│                   │                   │                    │
│            ┌──────┴───────┐    ┌──────┴───────┐           │
│            │   Shared     │    │  Background  │           │
│            │   State      │    │  Tasks       │           │
│            └──────────────┘    └──────────────┘           │
│                                                             │
└─────────────────────────────────────────────────────────────┘
         │                          │
         ▼                          ▼
┌─────────────────┐        ┌─────────────────┐
│  Discord API    │        │  Web Browser    │
│  (Bot)          │        │  (Panel)        │
└─────────────────┘        └─────────────────┘
```

---

## Discord Integration

### Gateway Events

Rustmail reacts to various Discord gateway events. Here are the main ones:

| Event                | Handler                 | Purpose                   |
|----------------------|-------------------------|---------------------------|
| `ready`              | `ReadyHandler`          | Initialize bot state      |
| `message_create`     | `GuildMessagesHandler`  | Process DMs and commands  |
| `interaction_create` | `InteractionHandler`    | Handle slash commands     |
| `typing_start`       | `TypingProxyHandler`    | Forward typing indicators |

All event handlers are located in `crates/rustmail/src/handlers/`.

### Commands System

Commands are defined in `crates/rustmail/src/commands/`:

```
commands/
├── mod.rs               # CommandRegistry and register_all
├── command.rs           # Command trait
├── invocation.rs        # Invocation: who ran a command, where, and how to reply
├── usage.rs             # Usage and Argument: how a command is typed, for usage errors and help
├── slash_options.rs     # SlashOptions: owned slash options, subcommand path, context menu target
├── ticket.rs            # Shared helpers: the ticket of the invoking channel, its status
├── close/               # One folder per command: mod.rs (definition + run), args.rs (parsers + tests)
└── ...
```

A command implements the `Command` trait once for both surfaces (slash and text):

- `parse_text` turns what follows the command name into a typed `Args`, and `parse_slash` does the same from `SlashOptions`. Both are pure and unit-tested.
- `run(args, &Invocation, &Config)` holds the behaviour. It answers with `invocation.reply(...)` or `invocation.reply_translated(...)`, and reports problems by returning an error.
- `name`, `aliases`, `surfaces` (both, slash only, text only), `ephemeral`, `community`, `slash_definitions` and `community_definitions` describe it.
- `usages` describes how the command is typed: one `Usage` per form (one per subcommand), each with its arguments, what each one expects and an example. It is for display only: reading what was typed stays the work of the parsers.
- Subcommands are read by `SlashOptions::subcommand()`, e.g. `["roles", "add"]` for `/category roles add`.

The dispatchers (`handlers/guild_interaction_handler.rs`, `handlers/guild_messages_handler.rs`) own everything around `run`: the staff check, maintenance mode, deferring slash commands (ephemerally outside the staff guild), and answering errors on either surface. Commands never defer. The arguments of a slash command are read before the defer, so a usage error is private even where the answer would be public.

`/help`, `!help` and usage errors are all written from `usages`, for the surface in use and the configured prefix. The tests in `commands/usage_tests.rs` run every example through the real parser, and compare the slash usages with the options sent to Discord.

Every command is registered in `register_all` (`commands/mod.rs`). What a command needs from the running bot (shutdown receiver, logs pagination store, maintenance flag) comes from `CommandServices` and is stored on the command struct. `CommandRegistry` panics at startup if two commands share a name or alias.

Errors returned by a command, a button or a form become a Notice in `errors/notice.rs`. Its `match` covers every error, so a new one does not compile until it says what Discord shows:

- A **usage error** says what is wrong with what was typed, what was expected, and shows the usage and an example. Parsers return it with `USAGE.given(typed, &ARGUMENT)`, `USAGE.missing(&ARGUMENT)` or `USAGE.wrong(&ARGUMENT, headline)`.
- A **refusal** gives a reason and what to do next.
- An **unexpected error** only shows a short reference code. The same code is printed in the terminal next to the cause, which never reaches Discord. Keep the cause in the error, with `.map_err(failed_to("rename a ticket"))` for example.

Only the person who caused the error sees it: it is private on slash commands, buttons and forms, and a reply to the command on text.

A direct message that does not reach the team is an `Undelivered` (`errors/undelivered.rs`), which has its own Notice: a user never reads about commands, roles, settings or staff. Live messages, messages waiting for a category and recovered messages all go through `forward_to_ticket` or `send_to_thread`, and each of these paths tells the user once.

---

## API Architecture

The HTTP server uses Axum with these route groups:

```
/api
├── /health         # Health check
├── /auth           # OAuth2 flow
│   ├── /login
│   ├── /callback
│   └── /logout
├── /bot            # Bot control
│   ├── /status
│   ├── /start
│   ├── /stop
│   ├── /restart
│   ├── /presence
│   ├── /profile
│   ├── /version
│   ├── /statistics
│   ├── /config
│   └── /tickets
├── /apikeys        # API key management
├── /categories     # Ticket categories
├── /admin          # Administration
├── /user           # User info
├── /panel          # Panel access check
└── /externals      # External integrations
    └── /tickets/create
```

### Middleware

- Session authentication (cookie-based)
- API key authentication (header-based)
- Permission checking

---

## Database Layer

### Connection Pool

SQLx manages a connection pool to the SQLite database:

```rust
let connect_options = SqliteConnectOptions::from_str(&format!("sqlite://{}", db_path))?
    .journal_mode(SqliteJournalMode::Wal)
    .synchronous(SqliteSynchronous::Normal)
    .busy_timeout(Duration::from_secs(5));

let pool = SqlitePoolOptions::new()
    .max_connections(10)
    .acquire_timeout(Duration::from_secs(10))
    .connect_with(connect_options)
    .await?;
```

### Migrations

Schema changes use SQLx migrations:

```
migrations/
├── 20250815145017_create_tables.sql
├── 20250815161000_unique_open_and_metadata.sql
└── ...
```

Migrations run automatically at startup.

### Query Pattern

Database operations in `crates/rustmail/src/db/operations/`:

```rust
pub async fn get_thread_by_id(thread_id: &str, pool: &SqlitePool) -> Option<Thread> {
    sqlx::query_as!(
        Thread,
        "SELECT id, user_id, user_name, channel_id FROM threads WHERE id = ? AND status = 1",
        thread_id
    )
    .fetch_optional(pool)
    .await
    // Errors are logged, then mapped to None
}
```

---

## Internationalization

### Bot (rustmail)

Internal i18n system in `crates/rustmail/src/i18n/`, with the message lookup in `crates/rustmail/src/errors/dictionary.rs`:

```rust
pub enum Language {
    English,
    French,
}

impl ErrorDictionary {
    pub fn get_message(&self, key: &str) -> Option<&DictionaryMessage> {
        // Translation lookup
    }
}
```

The messages the bot writes itself are moving from this dictionary to **Notices**
([#649](https://github.com/Rustmail/rustmail/issues/649)):

- `i18n/texts/` holds the `Text` enum: one variant per text, with its values. Each language is a function that handles
  every variant, so a missing translation does not compile. Counts, durations and dates are written there too.
- `notices/` holds the `Notice` enum: confirmation, information, warning, usage error, refusal and unexpected error.
  `Notice::to_message` is the one place that decides how each kind looks on Discord.
- `clippy.toml` forbids passing text directly to Discord's messages, embeds, buttons, forms and commands. Code that has
  not moved yet carries an `#[expect(clippy::disallowed_methods)]` that names the issue that will remove it.

### Panel (rustmail_panel)

JSON-based translations embedded at compile time (`include_str!` in `main.rs`):

```
crates/rustmail_panel/src/i18n/
├── mod.rs
├── config.rs
├── yew.rs
├── en/
│   └── en.json
└── fr/
    └── fr.json
```

---

## Background Tasks

Long-running tasks managed by Tokio:

| Task               | Module                          | Purpose                         |
|--------------------|---------------------------------|---------------------------------|
| Reminders          | `modules/reminders.rs`          | Schedule and fire reminders     |
| Scheduled closures | `modules/scheduled_closures.rs` | Auto-close tickets              |
| Inactive tickets   | `modules/inactive_tickets.rs`   | Schedule closure when inactive  |
| Thread status      | `modules/threads_status.rs`     | Update ticket channel names     |
| Update checker     | `modules/update_checker.rs`     | Announce new Rustmail releases  |

---

## State Management

### Shared State

Global state shared across handlers:

```rust
pub struct Config {
    pub bot: BotConfig,
    pub thread: ThreadConfig,
    // ...
    pub db_pool: Option<SqlitePool>,
    pub thread_locks: Arc<std::sync::Mutex<HashMap<u64, Arc<tokio::sync::Mutex<()>>>>>,
}
```

### Thread Locking

Prevents race conditions on ticket operations:

```rust
let lock = get_thread_lock(config, key);
let _guard = lock.lock().await;
// Thread-safe operations
```

---

## Build Pipeline

### Development

```bash
# Panel (requires trunk), first: the bot embeds its output
cd crates/rustmail_panel
trunk build --release --dist ../rustmail/static
cd ../..

# Bot only
cargo build -p rustmail

# All
cargo build --workspace
```

### Release

```bash
# Panel with optimization
cd crates/rustmail_panel
trunk build --release --dist ../rustmail/static
cd ../..

# Optimized build
cargo build --release -p rustmail
```

### CI/CD

GitHub Actions workflows:

`ci.yml`, on every push and pull request:
1. Check formatting
2. Build panel WASM
3. Run clippy with warnings denied, on the Rust version pinned in `CLIPPY_TOOLCHAIN`
4. Build and test the `rustmail` crate

`release-ci.yml`, on `v*` tags:
1. Build panel WASM
2. Build and test the `rustmail` crate
3. Create the GitHub release and its binaries
4. Build and push Docker image

---

## Extension Points

### Adding Commands

1. Create `crates/rustmail/src/commands/<name>/` with `mod.rs` (a struct implementing `Command`) and `args.rs` (the `Args` type, the `Usage` of each form, `parse_text`/`parse_slash` and their tests). See `commands/close/`.
2. Register it with `registry.register(...)` in `register_all` (`commands/mod.rs`) and re-export it from `commands/mod.rs`.
3. Add the texts of its usages to `i18n/texts/`, its other keys to `en.rs` and `fr.rs` in `i18n/language/`, and document the command in `docs/guides/commands.md`.

### Adding API Endpoints

1. Create handler in `crates/rustmail/src/api/handler/`
2. Add route in `crates/rustmail/src/api/routes/`
3. Apply middleware as needed

### Adding Translations

See [Translations](./contributing.md#translations) in the contributing guide.
