# CLAUDE.md

Rustmail is a Discord modmail bot in Rust: one binary runs the bot (serenity), an HTTP API with an embedded web panel (axum, Yew/WASM) and a SQLite database (sqlx).

## Docs

- `docs/content/docs/development/architecture.md`: crates, command system, API, database, background tasks
- `docs/content/docs/development/building.md`: panel build, SQLx setup, troubleshooting
- `docs/content/docs/development/contributing.md`: steps to add a command, an endpoint, a migration or a language

## Commands

```bash
mkdir -p crates/rustmail/static            # embedded at compile time, must exist
SQLX_OFFLINE=true cargo test -p rustmail   # append part of a test name to filter
SQLX_OFFLINE=true cargo clippy --workspace -- -D warnings
cargo fmt --all --check
cargo sqlx prepare --workspace             # after changing a `query!`, needs DATABASE_URL on a migrated database
cargo run -p rustmail -- --help            # lists the environment variable overrides
pnpm --dir docs install && pnpm --dir docs build   # docs site (Fumadocs), pages in docs/content/docs
```

The cargo-husky pre-commit hook runs the tests, `cargo check` and the format check on the working tree, not on the staged content.

## Not covered by the docs

- **Bot lifecycle**: `run_bot` runs as a task whose handle and shutdown sender live in `BotStatus::Running`, so the API can start, stop and restart the bot without restarting the process. The API queries the running bot through `BotCommand` (handlers in `panel_commands/`).
- **Server modes**: the community and staff guilds can differ. Use `config.bot.get_staff_guild_id()` and `config.bot.get_community_guild_id()`, never assume one guild.
- **Imports**: import through `crate::prelude::<area>::*`, not deep paths. Re-export new public items in the relevant `mod.rs`.
- **User-facing text**: never hardcode it. Add a key to `i18n/language/en.rs` (the reference) and `fr.rs`, then send it with `MessageBuilder` and `.translated_content(key, ...)`.

## Rules

- No code comments and no doc comments: make intent clear through names and types.
- Commits: `type(scope): message`, subject line only, no body. Never add a `Co-Authored-By` line or any AI attribution.

## Agent skills

### Issue tracker

Issues live in GitHub Issues on `Rustmail/rustmail`, managed with the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Default vocabulary: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: one root `GLOSSARY.md` plus `docs/adr/`, both created lazily. See `docs/agents/domain.md`.
