---
title: Building from Source
description: Build Rustmail from source. Rust toolchain, WASM target for the web panel, development builds, tests, cross-compilation and Docker image.
---

This guide covers compiling Rustmail from source code.

---

## Prerequisites

### Rust Toolchain

Install Rust via rustup:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Minimum version: **Rust 1.94+** (required by SQLx 0.9)

Verify installation:
```bash
rustc --version
cargo --version
```

### WASM Target (for Panel)

If building the web panel:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
```

The build also calls `wasm-opt` (from [Binaryen](https://github.com/WebAssembly/binaryen/releases)) to shrink the output. Without it in your PATH, the build still succeeds but the WASM file is not optimized.

### System Dependencies

**Debian/Ubuntu:**
```bash
apt-get install build-essential pkg-config
```

**Fedora:**
```bash
dnf install gcc
```

**macOS:**
```bash
xcode-select --install
```

**Windows:**
- Visual Studio Build Tools with C++ workload
- Or use WSL2 with Linux instructions

---

## Clone Repository

```bash
git clone https://github.com/Rustmail/rustmail.git
cd rustmail
```

---

## Build Commands

### Bot Only (Quick)

The bot embeds `crates/rustmail/static/` at compile time, so that folder must exist. Build the panel once, or create an empty folder to build without the panel:

```bash
mkdir -p crates/rustmail/static
cargo build -p rustmail --release
```

Output: `target/release/rustmail`

### Panel Only

```bash
cd crates/rustmail_panel
trunk build --release --dist ../rustmail/static
```

Output: `crates/rustmail/static/`

### Full Build (Panel + Bot)

The panel must be built first and placed in `crates/rustmail/static/` so the bot can embed it:

```bash
# Build panel and output to bot's static folder
cd crates/rustmail_panel
trunk build --release --dist ../rustmail/static
cd ../..

# Build bot (embeds the panel)
cargo build -p rustmail --release
```

Output: `target/release/rustmail` (single binary with embedded panel)

---

## Development Build

For faster iteration during development:

```bash
# Debug build (faster compile, slower runtime)
cargo build -p rustmail

# Run directly
cargo run -p rustmail

# With automatic recompilation
cargo install cargo-watch
cargo watch -x "run -p rustmail"
```

### Panel Development

```bash
# The Trunk build hook expects this folder to exist
mkdir -p crates/rustmail/static

cd crates/rustmail_panel

# Development server with hot reload
trunk serve

# Opens at http://localhost:8080
```

---

## Running Tests

```bash
# All tests
cargo test --workspace

# Specific crate
cargo test -p rustmail

# With output
cargo test -- --nocapture
```

---

## Checking Code

```bash
# Type checking without building
cargo check --workspace

# Linting
cargo clippy --workspace

# Formatting
cargo fmt --all --check
```

---

## Build Optimization

### Custom Release Profile

You can add a custom release profile to your workspace `Cargo.toml` for optimized builds:

```toml
[profile.release]
lto = true
codegen-units = 1
opt-level = 3
```

### Smaller Binary

For reduced binary size, use:

```toml
[profile.release]
strip = true
lto = true
codegen-units = 1
opt-level = "z"
```

Note: These profiles increase compile time but produce smaller/faster binaries.

---

## Cross-Compilation

### Linux to Windows

```bash
rustup target add x86_64-pc-windows-gnu
cargo build -p rustmail --release --target x86_64-pc-windows-gnu
```

### Linux to macOS

Cross-compilation to macOS requires additional setup. Consider using GitHub Actions or a macOS machine.

### Using Cross

For easier cross-compilation:

```bash
cargo install cross

# Build for various targets
cross build -p rustmail --release --target x86_64-unknown-linux-musl
cross build -p rustmail --release --target aarch64-unknown-linux-gnu
```

---

## Docker Build

The `Dockerfile` does not compile Rustmail: it copies a prebuilt Linux binary from `bin/<arch>/rustmail` (`amd64` or `arm64`). The binary must run with the glibc of the Debian release named in the `Dockerfile`, or be a static musl build. Put your binary there, then build the image locally:

```bash
mkdir -p bin/amd64
cp target/release/rustmail bin/amd64/rustmail
docker build -t rustmail:local .
```

Multi-platform build (needs both `bin/amd64/rustmail` and `bin/arm64/rustmail`):

```bash
docker buildx build \
  --platform linux/amd64,linux/arm64 \
  -t rustmail:local .
```

---

## Documentation Site

The documentation is a Fumadocs site in `docs/`, separate from the Cargo workspace. Its pages are the Markdown files in `docs/content/docs/`, and the `meta.json` files set their order. It needs Node.js 24+ and pnpm:

```bash
pnpm --dir docs install
pnpm --dir docs dev
```

Build the static site into `docs/out/`, or the nginx image that serves it:

```bash
pnpm --dir docs build
docker build -f Dockerfile.docs -t rustmail-docs .
```

---

## Troubleshooting

### Trunk Not Found

```bash
cargo install trunk
```

Ensure `~/.cargo/bin` is in your PATH.

### WASM Build Errors

```bash
# Ensure target is installed
rustup target add wasm32-unknown-unknown

# Update trunk
cargo install trunk --force
```

### Out of Memory

Large builds may need more memory:

```bash
# Limit parallel jobs
cargo build -j 2 --release
```

### SQLx Compile-Time Verification

SQLx verifies queries at compile time, against the database in `DATABASE_URL` if it is set, or against the metadata in `.sqlx/` otherwise. If you see database errors, use offline mode:

```bash
SQLX_OFFLINE=true cargo build -p rustmail
```

Or point `DATABASE_URL` to a migrated database:
```bash
cargo install sqlx-cli --no-default-features --features sqlite
mkdir -p db
export DATABASE_URL="sqlite://./db/db.sqlite"
cargo sqlx database create
cargo sqlx migrate run
cargo build -p rustmail
```

After changing a query, regenerate `.sqlx/` with `DATABASE_URL` set:
```bash
cargo sqlx prepare --workspace
```

---

## IDE Setup

### RustRover / IntelliJ

The repository includes a pre-configured run configuration in `.run/Run.run.xml`.

This configuration:
1. Calls a RustRover external tool named "Trunk", which should build the panel into `crates/rustmail/static/`
2. Builds and runs the bot

The external tool is not part of the repository: create it in **Settings > Tools > External Tools**.

To use it:
1. Open the project in RustRover
2. Select "Run" from the run configurations dropdown
3. Click Run

The equivalent command:
```bash
cd crates/rustmail_panel && trunk build --release --dist ../rustmail/static && cd ../.. && cargo run -p rustmail
```

### VS Code

Recommended extensions:
- rust-analyzer
- CodeLLDB (debugging)
- Even Better TOML

Settings (`.vscode/settings.json`):
```json
{
  "rust-analyzer.cargo.features": "all",
  "rust-analyzer.check.command": "clippy"
}
```

---

## Project Layout Reference

```
rustmail/
├── Cargo.toml              # Workspace manifest
├── Cargo.lock              # Dependency lock file
├── crates/
│   ├── rustmail/           # Main bot crate
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   └── static/         # Panel build output (embedded, not committed)
│   ├── rustmail_panel/     # Web panel crate (Yew/WASM)
│   │   ├── Cargo.toml
│   │   ├── Trunk.toml
│   │   ├── index.html
│   │   ├── tailwind.config.js
│   │   ├── static/         # Fonts and logo
│   │   └── src/
│   └── rustmail_types/     # Shared types crate
│       ├── Cargo.toml
│       └── src/
├── migrations/             # SQLite migrations
├── .sqlx/                  # SQLx offline query metadata
├── docs/                   # Documentation site (Fumadocs)
├── .run/                   # IDE run configurations
├── config.example.toml     # Example configuration
└── Dockerfile
```
