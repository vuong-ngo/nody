# nody

[![CI](https://github.com/vuong-ngo/nody/actions/workflows/ci.yml/badge.svg)](https://github.com/vuong-ngo/nody/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**nody** — *The Terminal Knowledge Base*. A lightweight, fast Markdown viewer and plain-text knowledge base built in Rust for terminal users.

> **Status:** Early development — building toward `v0.1.0` (MVP Terminal Markdown Viewer).

## Local Development

Requires the Rust `stable` toolchain (automatically configured via `rust-toolchain.toml`).

```bash
# Run the application
cargo run

# Run the same checks enforced by CI
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo build --release --locked
```

## Documentation
- [Documentation Index](docs/README.md)
- [Architecture](docs/architecture.md)
- [Development & Workflow Rules](docs/development.md)
- [Architecture Decisions](docs/decisions/README.md)
- [Contributing Guide](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)

## License

Licensed under the [MIT License](LICENSE).
