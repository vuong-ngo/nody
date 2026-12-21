# nody

[![CI](https://github.com/vuong-ngo/nody/actions/workflows/ci.yml/badge.svg)](https://github.com/vuong-ngo/nody/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**nody** — *The Terminal Knowledge Base*. A lightweight, fast Markdown viewer and plain-text knowledge base built in Rust for terminal users.

> **Status:** Early development — actively working toward `v0.1.0` (MVP Terminal Markdown Viewer).

## Features (Planned for `v0.1.0`)
- Fast, interactive TUI for reading Markdown files directly in your terminal
- Vim-style keyboard navigation (`j`/`k`, `g`/`G`, `PageUp`/`PageDown`, `q`)
- Clean rendering for headings, emphasis, lists, task lists, blockquotes, and code blocks
- Responsive line wrapping with Unicode support and panic-safe terminal restoration

## Documentation
- [Project Scope & Roadmap](docs/PROJECT_SCOPE.md)
- [Architecture & ADRs](docs/ARCHITECTURE.md)
- [Git & Contribution Workflow](docs/GIT_WORKFLOW.md)
- [Changelog](CHANGELOG.md)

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
