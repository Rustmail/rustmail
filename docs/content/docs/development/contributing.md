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
2. Parse each surface into a typed `Args` in `args.rs`, with unit tests
3. Register it in `register_all` (`commands/mod.rs`)
4. Add to documentation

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

### Adding a New Language

1. Add variant to `Language` enum in `crates/rustmail/src/i18n/languages.rs`
2. Create translation module in `crates/rustmail/src/i18n/language/` and load it in `crates/rustmail/src/errors/dictionary.rs`
3. Add JSON file for panel in `crates/rustmail_panel/src/i18n/<lang>/<lang>.json` and register it in `crates/rustmail_panel/src/main.rs`
4. Test all strings render correctly

### Updating Translations

Only English and French are fully translated. The other languages fall back to the configured fallback language for missing messages.

- Keep English and French in sync
- Use English as the source
- Maintain consistency in terminology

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
