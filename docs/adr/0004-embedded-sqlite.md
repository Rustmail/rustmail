---
status: "accepted, expected to be revisited with #443"
---

# SQLite is embedded in the bot

Rustmail stores its data in an embedded SQLite database. The reason is simplicity: there is no database server to set up. An external database is planned as an option (#443), and SQLite stays the default.

## Consequences

What ties the code to SQLite today:

- **Driver**: `sqlx` is built with its `sqlite` feature only.
- **Connection**: `init_database` creates a local file and sets SQLite options (WAL, synchronous mode, busy timeout). `RUSTMAIL_DATABASE_URL` is read as a file path, not as a URL.
- **Types**: functions take a `SqlitePool` directly, in the database code as well as in the commands, handlers, background modules and API. Nothing abstracts the database.
- **Checked queries**: the `query!` macros are checked at compile time against the metadata in `.sqlx/`, which is all generated for SQLite.
- **SQL dialect**: queries use `strftime`, `datetime('now')`, `date(..., 'unixepoch')`, `INSERT OR IGNORE`, `INSERT OR REPLACE` and `COLLATE NOCASE`. Some of them are written in the API handlers, outside `db/operations/`.
- **Column types**: `threads.closed_at` is declared `DATETIME` but stores a Unix timestamp, which SQLite accepts.
- **Results and errors**: the ids of new Reminders and API keys come from `last_insert_rowid()`, and a second open Ticket for the same User is detected by SQLite's error code 2067.
- **Migrations**: there is one set, written for SQLite (`AUTOINCREMENT`, `rowid`, `strftime` defaults).
