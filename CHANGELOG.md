# Changelog

All notable changes to `nody` will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Rust project foundation (`Cargo.toml` metadata and strict `[lints]`, `rust-toolchain.toml`, `rustfmt.toml`, `src/lib.rs` + `src/main.rs` split, and committed `Cargo.lock`).
- Lean GitHub Actions CI/CD workflows (`.github/workflows/ci.yml` and `.github/workflows/release.yml`) and weekly Dependabot updates.
- GitHub Issue templates, Pull Request template, and `CONTRIBUTING.md` guidelines.
- Initial project documentation (`docs/README.md`, `docs/architecture.md`, `docs/development.md`, and `docs/decisions/`).
- CLI argument parsing (`clap`), structured `AppError` (`thiserror`), UTF-8 file loader with BOM/CRLF normalization, and unit + CLI end-to-end tests.
- Panic-safe RAII `TerminalSession` (`ratatui` + `crossterm`), minimal TUI shell with `q`/`Esc`/`Ctrl+C` exit, and headless `TestBackend` UI tests.
- Unidirectional `Action` / `App` state engine with Vim-style scrolling (`j`/`k`, `d`/`u`, `PageUp`/`PageDown`/`Space`, `g`/`G`), resize clamping, and progress status bar (`Line X/Y (Z%)`).
- Pure CommonMark + GFM Markdown renderer (`pulldown-cmark` + `unicode-width`) supporting headings, emphasis, code blocks, nested lists, task lists, blockquotes, rules, links, and dynamic resize re-wrapping.
- Edge-case Markdown fixture suite (`tests/fixtures/*.md`), invariant tests (`tests/fixtures.rs`), and deterministic headless TUI snapshot tests (`tests/snapshots.rs` via `insta`).
