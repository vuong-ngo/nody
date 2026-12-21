# `nody` Architecture

This document outlines the module structure, data flow, and key Architecture Decision Records (ADRs) for `nody`. It is designed to keep `v0.1.0` simple while allowing clean expansion into `v0.2.0` and `v0.3.0`.

---

## 1. High-Level Data Flow

```mermaid
flowchart LR
    CLI["CLI Args (clap)"] --> Loader["File / Stdin Loader"]
    Loader --> Parser["Markdown Parser (pulldown-cmark)"]
    Parser --> Doc["Document Model (Styled Lines + Headings)"]
    Doc --> App["App State (Scroll, Mode, Selection)"]
    Input["Terminal Events (crossterm)"] --> App
    App --> UI["TUI Renderer (ratatui)"]
    UI --> Term["Terminal Screen"]
```

### Core Design Principles
1. **Decouple Markdown rendering from terminal I/O:**
   The `markdown/` module takes raw `&str` input and a target width, returning pure structured output (styled lines and heading metadata). This makes rendering logic fast and straightforward to test without a real TTY.
2. **Unidirectional state updates (`App`):**
   An input layer maps raw `KeyEvent` values into domain actions (`Action::ScrollDown`, `Action::JumpTop`, `Action::Quit`, etc.). `App::update(action)` mutates state; `ui::render(&app, frame)` is a pure read-only view of state.
3. **Thin `src/main.rs` + testable `src/lib.rs`:**
   - `src/main.rs`: Minimal entry point — parses CLI flags, initializes error handling and terminal hooks, and calls `nody::run(...)`.
   - `src/lib.rs`: Exports internal modules so integration tests under `tests/` can test the application API directly.

---

## 2. Target Directory Structure (`v0.1.0`)

```text
nody/
├── .github/
│   ├── workflows/
│   │   ├── ci.yml                  # Lint, format, docs, actionlint, tests, MSRV, release build
│   │   ├── security.yml            # Supply-chain & license audit via cargo-deny
│   │   └── release.yml             # Validate tag, reuse ci.yml, build binaries & publish release
│   ├── ISSUE_TEMPLATE/             # Bug report and feature request templates
│   ├── PULL_REQUEST_TEMPLATE.md    # Pre-merge checklist
│   └── dependabot.yml              # Weekly Cargo and GitHub Actions update checks
├── docs/
│   ├── PROJECT_SCOPE.md            # Vision, scope, roadmap, and MVP issue breakdown
│   ├── ARCHITECTURE.md             # System architecture and ADRs (this file)
│   └── GIT_WORKFLOW.md             # Branching, commits, PRs, and release workflow
├── src/
│   ├── main.rs                     # Binary entry point
│   ├── lib.rs                      # Library root
│   ├── cli.rs                      # (Issue #2) CLI arguments definition
│   ├── error.rs                    # (Issue #2) Application error types
│   ├── app.rs                      # (Issue #3-#4) Event loop and application state
│   ├── action.rs                   # (Issue #4) Keybinding to Action mapping
│   ├── markdown/                   # (Issue #5) Markdown parsing & styled line builder
│   └── ui/                         # (Issue #3-#5) Viewport and status bar widgets
├── tests/
│   └── fixtures/                   # (Issue #6) Sample .md files covering edge cases
├── Cargo.toml                      # Crate metadata, dependencies, and [lints]
├── Cargo.lock                      # Locked dependency versions (committed for binaries)
├── deny.toml                       # cargo-deny v2 policy (advisories, licenses, bans, sources)
├── rust-toolchain.toml             # Pins stable toolchain with rustfmt and clippy
├── rustfmt.toml                    # Formatting rules (max_width = 100, edition 2024)
├── CHANGELOG.md                    # Versioned change history
├── LICENSE                         # MIT License
└── README.md                       # Overview, installation, and usage guide
```

---

## 3. Architecture Decision Records (ADRs)

### ADR-001: Use `ratatui` + `crossterm` for the TUI Layer
- **Rationale:** `ratatui` is the de facto Rust TUI library and ships with `TestBackend` for deterministic rendering tests. `crossterm` provides reliable cross-platform terminal control across Linux, macOS, and Windows.
- **Trade-off:** Requires installing a panic hook so raw mode and the alternate screen are always restored if the process panics.

### ADR-002: Use `pulldown-cmark` for Markdown Parsing
- **Rationale:** Spec-compliant CommonMark parser with built-in GFM extensions (tables, strikethrough, task lists), high performance via pull-based event streaming, and minimal allocations.
- **Trade-off:** Requires a thin adapter layer to translate streaming `pulldown-cmark::Event` values into `ratatui` styled lines/spans.

### ADR-003: Commit `Cargo.lock` and Pin Toolchain
- **Rationale:** `nody` is distributed as an end-user binary rather than a downstream library crate. Committing `Cargo.lock` and building with `--locked` in CI/CD guarantees reproducible builds.

### ADR-004: Forbid `unsafe` and Enforce Strict Clippy Lints
- **Rationale:** Enabling `unsafe_code = "forbid"` along with `clippy::all` and `clippy::pedantic` from day one catches subtle bugs early and keeps the codebase idiomatic and maintainable.
