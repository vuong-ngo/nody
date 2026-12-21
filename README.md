# nody

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**nody** — *The Terminal Knowledge Base*. A lightweight, fast Markdown viewer and plain-text knowledge base built in Rust for terminal users.

> **Status:** Early development — actively working toward `v0.1.0` (MVP Terminal Markdown Viewer).

## Local Development

Requires the Rust `stable` toolchain (automatically configured via `rust-toolchain.toml`).

```bash
# Run the application
cargo run

# Run the same checks enforced by CI
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```

## License

Licensed under the [MIT License](LICENSE).
