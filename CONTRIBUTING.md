# Contributing to Bizzy

Thank you for your interest in contributing to **Bizzy**! We welcome bug reports, feature proposals, documentation improvements, and pull requests.

## Development Setup

1. Install the latest stable Rust toolchain via [rustup](https://rustup.rs/) (Rust 1.85+ / Edition 2024).
2. Clone the repository and run the server locally:

   ```bash
   git clone <repository-url>
   cd bizzy
   BIZZY_DEV_ASSETS_DIR=./web cargo run
   ```

3. Open `http://localhost:8080` in your browser. Edits in `web/` take effect immediately on browser refresh when `BIZZY_DEV_ASSETS_DIR=./web` is set.

## Quality Checks

Before opening a pull request, please verify:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

If you modify Docker packaging, also verify the container builds and starts cleanly:

```bash
docker build -t bizzy:dev .
```

## Design Principles

- **Exact Monetary Math:** Store and compute currency amounts in integer minor units (`i64` cents) rather than floats.
- **Zero External CDN Dependencies:** All UI assets, icons, and charts should work fully offline inside self-hosted Docker environments.
- **Single-Binary Simplicity:** Prefer bundled SQLite migrations and zero-config defaults so self-hosting stays effortless.
- **Security by Default:** Always parameterize SQL queries, escape HTML on the client, hash passwords with Argon2id, and avoid exposing stack traces to clients.

## Submitting Pull Requests

1. Fork the repository and create a descriptive feature branch (`feat/...` or `fix/...`).
2. Add or update integration tests in `tests/` for backend API changes.
3. Keep commits focused and well-described.
4. Open a pull request explaining the motivation, changes, and verification steps.
