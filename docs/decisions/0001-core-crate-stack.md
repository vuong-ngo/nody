# 0001: Core CLI, TUI, and Markdown Crate Stack

- **Status:** Accepted
- **Date:** 2026-12-23

## Context
`nody` requires a reliable, cross-platform Rust stack for CLI parsing, interactive terminal rendering, and CommonMark/GFM Markdown parsing while keeping compile times and dependency count minimal in the initial stage.

## Decision
Standardize on the following crates, added **just-in-time** only when the corresponding feature is implemented:
- **CLI & errors:** `clap` (`derive`) + `thiserror`
- **TUI layer:** `ratatui` + `crossterm`
- **Markdown & Unicode width:** `pulldown-cmark` + `unicode-width`
- **Testing (dev-dependencies):** `insta`, `assert_cmd`, `predicates`, `tempfile`

## Consequences
- **Pros:** Mature, pure-Rust cross-platform stack (Linux, macOS, Windows); `ratatui::backend::TestBackend` supports deterministic headless UI testing; `pulldown-cmark` covers CommonMark plus GFM extensions without `unsafe`.
- **Trade-offs:** `pulldown-cmark` exposes a low-level pull stream of events, requiring a thin custom adapter (`src/markdown/`) to build styled lines and wrap text accurately.
