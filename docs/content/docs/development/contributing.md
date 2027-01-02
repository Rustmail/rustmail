---
title: Contributing Guide
description: Contribute to Rustmail, an open source Discord modmail bot. Workflow, code style, tests, translations, and how to add a command or an API endpoint.
---

Thank you for your interest in contributing to Rustmail. This guide explains how to contribute effectively.

---

## Getting Started

1. Fork the repository on GitHub
2. Clone your fork locally
3. Set up the development environment (see [Building](./building.md))
4. Create a branch for your changes

```bash
git clone https://github.com/YOUR_USERNAME/rustmail.git
cd rustmail
git checkout -b feature/your-feature-name
```

---

## Development Workflow

### 1. Find or Create an Issue

- Check existing issues for something to work on
- For new features, open an issue first to discuss the approach
- Bug fixes can go directly to a pull request

### 2. Make Changes

- Write clean, readable code
- Follow existing patterns in the codebase
- Add tests for new functionality
- Update documentation as needed

### 3. Test Your Changes

```bash
# Run tests
cargo test --workspace

# Check formatting
cargo fmt --all --check

# Run linter
cargo clippy --workspace
```

### 4. Commit

Write clear commit messages:

```
feat: add snippet management command

- Add /snippet command for using saved responses
- Add snippet CRUD operations in database
- Include tests for snippet operations
```

Commit message prefixes:
- `feat:` - New feature
- `fix:` - Bug fix
- `docs:` - Documentation changes
- `refactor:` - Code refactoring
- `test:` - Test additions/changes
- `chore:` - Build/tooling changes

### 5. Submit Pull Request

- Push your branch to your fork
- Open a pull request against `main`
- Wait for review

---

## Code Style

### Rust

- Follow standard Rust conventions
- Use `cargo fmt` for formatting
- Address `cargo clippy` warnings
- Prefer explicit types over inference when it aids readability

```rust
// Good
let thread_id: u64 = message.channel_id.get();

// Also acceptable when obvious
let content = message.content.clone();
```

---

## Adding Features

### New Commands

1. Create a module in `crates/rustmail/src/commands/` and implement the `Command` trait (see `commands/close/`)
2. Describe how it is typed in `args.rs`, with one `Usage` per form (in `mod.rs` for a command without arguments), and return them from `usages`: usage errors and the help are written from them
3. Parse each surface into a typed `Args` in `args.rs`, with unit tests
4. Register it in `register_all` (`commands/mod.rs`)
5. Add to documentation

See [Architecture](./architecture.md#commands-system) for what the dispatchers handle for you.

### New API Endpoints

1. Create handler in `crates/rustmail/src/api/handler/`
2. Define route in `crates/rustmail/src/api/routes/`
3. Add authentication/authorization as needed
4. Document in `docs/content/docs/reference/api.md`

### Database Changes

1. Create migration in `migrations/`
2. Update relevant structs in `crates/rustmail/src/db/repr.rs`
3. Add database functions in `crates/rustmail/src/db/operations/`
4. Test the migration

---

## Pull Request Guidelines

### Before Submitting

- [ ] Code compiles without errors
- [ ] All tests pass
- [ ] Code is formatted (`cargo fmt`)
- [ ] No clippy warnings
- [ ] Documentation updated
- [ ] Commit messages are clear

### PR Description

Include:
- What the change does
- Why it's needed
- How to test it
- Any breaking changes

### Review Process

1. Maintainers will review the PR
2. Address feedback with additional commits
3. Once approved, the PR will be merged

---

## Testing

### Unit Tests

Place tests in the same file as the code:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_spec() {
        assert_eq!(parse_duration_spec("90"), Some(Duration::from_secs(90)));
        assert_eq!(parse_duration_spec("0m"), None);
    }
}
```

### Integration Tests

There are none yet. Once there are some, tests requiring multiple components go in a `tests/` directory.

### Running Specific Tests

```bash
# Single test
cargo test test_name

# Tests in a module
cargo test module_name::

# With output
cargo test -- --nocapture
```

---

## Translations

The bot is offered in a language only once every text exists in it: English and French today. There is no fallback
language.

### Adding a Text

Messages of the bot are moving to Notices, whose texts are checked by the compiler
([architecture](./architecture.md#internationalization)). For a message that is already a Notice:

1. Add a variant to `Text` in `crates/rustmail/src/i18n/texts/mod.rs`, with the values it shows
2. Write it in `english.rs` and `french.rs`, next to it

Then follow the writing rules. A test finds typed-out commands, exclamation marks and the forbidden words listed in
`writing_rules.rs`:

- Say what happened first, then what to do
- Use the words of `GLOSSARY.md`, "ticket" and not "thread", and "vous" in French
- No exclamation mark, no "successfully"
- Never type out a command such as `!close`: the prefix can be changed, so the command is a value of the text

The other messages are still in `crates/rustmail/src/i18n/language/en.rs` and `fr.rs`. A test fails when a key exists in
only one of them.

### Adding a New Language

1. Add a variant to the `Language` enum in `crates/rustmail/src/i18n/languages.rs`, and the names it answers to in `from_str`: a
   name that is missing there starts the bot in English
2. Write every text in `crates/rustmail/src/i18n/texts/<language>.rs`, and add the file to `writing_rules.rs`
3. Write every key in `crates/rustmail/src/i18n/language/<code>.rs`, and load it in `crates/rustmail/src/errors/dictionary.rs`
4. Offer it in the panel: `BOT_LANGUAGES` in `crates/rustmail_panel/src/utils/bot_language.rs`
5. Translate the panel in `crates/rustmail_panel/src/i18n/<code>/<code>.json`, register it in `crates/rustmail_panel/src/main.rs` and in `LANGUAGES` in `components/language_switcher.rs`

---

## Reporting Issues

### Bug Reports

Include:
- Rustmail version
- Operating system
- Steps to reproduce
- Expected vs actual behavior
- Relevant logs

### Feature Requests

Include:
- Use case description
- Proposed solution
- Alternative approaches considered

---

## Communication

- GitHub Issues - Bug reports, feature requests
- GitHub Discussions - Questions, ideas
- Discord Server - Real-time chat

---

## License

By contributing, you agree that your contributions will be licensed under the AGPLv3 license.

---

## Recognition

Contributors are recognized in:
- Git history
- Release notes for significant contributions
