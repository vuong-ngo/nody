# Architecture

This is a **living document** describing the architecture, interface contracts, and systems invariants of `nody`. Update it in the same pull request whenever module boundaries or contracts change.

---

## 1. Vision & Design Boundaries

**`nody`** is a lightweight terminal Markdown viewer written in Rust, designed to grow cleanly into a plain-text terminal knowledge base.

- **Plain-text first:** All content stays in standard UTF-8 `.md` files on disk — never a proprietary database.
- **Fast & keyboard-first:** Cold start and initial render under 50 ms for typical documents (< 1 MB) with Vim-style navigation.
- **Explicit non-goals:** No embedded browser or JavaScript runtime, no built-in WYSIWYG editor (editing delegates to `$EDITOR`), and no proprietary cloud sync server.

---

## 2. Current vs. Planned Module Layout

### Current Codebase (`v0.1.0` Core Complete)
```text
src/
├── main.rs              # Thin binary entry point (CLI parse, TTY check, exit codes)
├── lib.rs               # Core library root (`execute`, `run`, `run_tui`, re-exports)
├── cli.rs               # CLI argument definitions (`clap` derive)
├── error.rs             # Structured `AppError` enum (`thiserror`)
├── loader.rs            # UTF-8 file validation, BOM stripping, CRLF normalization
├── action.rs            # Pure `Event`/`KeyEvent` to domain `Action` mapper
├── app.rs               # Unidirectional `App` state, bounded scroll, resize re-wrap
├── terminal.rs          # RAII `TerminalSession` (`Drop`) + panic hook + size query
├── ui.rs                # Stateless `ratatui` scrollable styled viewport & status bar
└── markdown/
    ├── mod.rs           # Pure CommonMark + GFM renderer (`pulldown-cmark`)
    └── wrap.rs          # Unicode-width-aware styled span wrapper (`unicode-width`)
```

### Target Data Flow
```mermaid
flowchart LR
    CLI["CLI Args (clap)"] --> Loader["File Loader (UTF-8)"]
    Loader --> Parser["Markdown Renderer (pulldown-cmark)"]
    Parser --> Doc["Document Model (Styled Lines)"]
    Doc --> App["App State (Scroll & Viewport)"]
    Events["Terminal Events (crossterm)"] --> Action["Action Mapper"]
    Action --> App
    App --> UI["TUI View (ratatui)"]
    UI --> Term["Terminal Session (RAII)"]
```

---

## 3. Target Interface Contracts (`v0.1.0`)

### CLI & Exit Codes
```text
nody <FILE>         Open a Markdown file in the interactive TUI
nody -h | --help    Print usage help
nody -V | --version Print version information
```

| Exit Code | Meaning |
|---|---|
| `0` | Clean exit (normal quit, `--help`, or `--version`) |
| `1` | Runtime error (missing file, directory path, permission denied, invalid UTF-8, or TTY I/O failure) |
| `2` | Invalid CLI usage/arguments (handled by `clap`) |

### TUI Layout & Keybindings
```text
┌─ README.md ──────────────────────────────────────────────────────────┐
│ # nody                                                               │
│                                                                      │
│ A lightweight, fast **Markdown viewer** for terminal users.          │
│                                                                      │
│   > Clean hierarchy, Vim keybindings, zero Electron overhead.        │
│                                                                      │
├──────────────────────────────────────────────────────────────────────┤
│ README.md  |  Line 1/42 (0%)  |  j/k: scroll  g/G: top/end  q: quit  │
└──────────────────────────────────────────────────────────────────────┘
```

| Keys | Action |
|---|---|
| `j` / `Down` | Scroll down 1 line |
| `k` / `Up` | Scroll up 1 line |
| `d` / `PageDown` / `Space` | Scroll down half page (`PageDown`/`Space`: full page) |
| `u` / `PageUp` | Scroll up half page (`PageUp`: full page) |
| `g` / `Home` | Jump to top |
| `G` / `End` | Jump to bottom |
| `q` / `Esc` / `Ctrl+c` | Quit cleanly and restore terminal |

### Markdown Rendering Baseline
Headings (`H1`–`H6`), paragraphs with Unicode-aware wrapping, bold/italic/strikethrough emphasis, inline code, fenced/indented code blocks, ordered/unordered nested lists, GFM task lists (`- [ ]`/`- [x]`), blockquotes, horizontal rules, and links.

---

## 4. Core Systems Invariants

1. **Panic-safe terminal restoration:** Raw mode and the alternate screen are owned by an RAII guard (`TerminalSession`) paired with a panic hook so the user's shell is always restored cleanly on exit, error, or panic.
2. **Pure rendering core:** `markdown::render(source, width)` performs zero TTY or filesystem I/O, making rendering deterministic and fast to test.
3. **Unidirectional state loop:** `KeyEvent` $\rightarrow$ `Action` $\rightarrow$ `App::update(action)` $\rightarrow$ read-only `ui::draw(&app, frame)`.
4. **Bounded scroll invariant:** `scroll_offset` is always clamped to `0..=total_lines.saturating_sub(viewport_height)`, including immediately after terminal resize events.
5. **No `unsafe` code:** Enforced crate-wide via `[lints.rust] unsafe_code = "forbid"` in `Cargo.toml`.

---

## 5. Testing Strategy

`src/` contains core production code only; test suites are separated cleanly under `tests/` by domain:

1. **Module & API tests (`tests/app.rs`, `tests/action.rs`, `tests/error.rs`, `tests/loader.rs`, `tests/terminal.rs`, `tests/markdown.rs`, `tests/ui.rs`):** Exercise public library contracts, scroll bounds, key-to-action mapping, file validation errors, and Markdown rendering.
2. **Fixture & invariant tests (`tests/fixtures/*.md`, `tests/fixtures.rs`):** Empty files, large documents, Vietnamese/Unicode diacritics, wide characters/emoji, deeply nested lists, and malformed Markdown across terminal widths.
3. **TUI snapshot tests (`tests/snapshots.rs` via `TestBackend` + `insta`):** Deterministic headless frame snapshots under `tests/snapshots/` across multiple terminal sizes (`80x24`, `40x12`, `48x16`, `60x18`) and resize/scroll transitions.
4. **CLI E2E tests (`tests/cli.rs`, `tests/fixtures.rs` via `assert_cmd` + `predicates`):** Real binary execution verifying `--help`, `--version`, `stderr` diagnostics, fixture output, and exit codes.
