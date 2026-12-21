# `nody` Project Scope & Product Requirements

## 1. Vision
**`nody`** is a lightweight terminal Markdown viewer and knowledge base written in **Rust** for people who live in the command line:
- **Short-term focus:** Read Markdown documents directly in the terminal with crisp layout, fast Vim-style keyboard navigation, and instant startup.
- **Long-term vision (*The Terminal Knowledge Base*):** Evolve into a plain-text personal knowledge base supporting directory browsing, bidirectional links (`[[wiki-link]]`), and quick note capture without heavyweight Electron apps.

---

## 2. Problem & Target Audience

### Problem
- Reading `.md` files with `cat` or `less` offers no visual hierarchy for headings, lists, blockquotes, or code blocks.
- Switching to a browser or IDE just to read a `README.md`, technical doc, or local note breaks terminal flow.
- Many terminal Markdown tools only print static output to stdout without smooth interactive scrolling, search, or a table of contents.

### Target Audience
- Software engineers, DevOps engineers, and power users working primarily in the terminal (Linux, macOS, Windows).
- Plain-text note takers (Zettelkasten / Second Brain workflows) who value speed, keyboard ergonomics, and full ownership of `.md` files.

---

## 3. Scope Boundaries

### In Scope (Phased Roadmap)
- Parsing and rendering Markdown (CommonMark plus common GFM extensions: tables, strikethrough, task lists).
- Interactive TUI with smooth Vim-style keyboard navigation.
- Accurate Unicode / multi-byte / wide-character width handling and responsive terminal resizing.
- Reading documents from file paths or piped `stdin` (`cat README.md | nody`).
- Progressive expansion into directory browsing, in-document search, table of contents (TOC), themes, and note linking.

### Out of Scope (Non-Goals)
- Building a full WYSIWYG editor to replace Neovim/Helix/Emacs (editing will delegate to `$EDITOR`).
- Hosting a proprietary cloud sync backend (sync is left to Git, Syncthing, or similar user-controlled tools).
- Embedding a web browser or executing JavaScript inside Markdown files.
- Storing notes in a proprietary database — all content remains standard plain-text `.md` files.

---

## 4. Non-Functional Requirements
- **Performance:** Cold start and initial render for typical Markdown files (< 1 MB) under 50 ms.
- **Terminal safety:** Always restore terminal state cleanly on normal exit, `Ctrl+C`, or unexpected panics.
- **Cross-platform support:** Tested via CI and packaged for Linux (`x86_64`), macOS (`arm64`), and Windows (`x86_64`).
- **Code quality:** Zero `unsafe` code (`unsafe_code = "forbid"`), enforced `rustfmt`, `clippy -D warnings`, and automated unit/snapshot tests.

---

## 5. Release Roadmap

### Milestone `v0.1.0` — MVP: Terminal Markdown Viewer
Goal: A fast, reliable daily driver for reading a single `.md` file in the terminal.
- CLI accepting a `.md` file path with `--help`, `--version`, and clear error messages.
- Core TUI layout: scrollable document viewport + status bar (filename, scroll progress `%`, key hints).
- Keyboard navigation: `j`/`k`, `↑`/`↓`, `PageUp`/`PageDown`, `g`/`G`, `q`/`Esc`.
- Core Markdown rendering: Headings (`H1`–`H6`), paragraphs, bold, italic, strikethrough, inline code, fenced code blocks, ordered/unordered lists, task lists, blockquotes, and horizontal rules.
- Clean terminal resize handling and accurate Unicode line wrapping.
- Automated test suite + cross-platform binaries via GitHub Releases.

### Milestone `v0.2.0` — Power Reader
Goal: Feature-complete reading experience for technical documentation.
- Syntax highlighting for fenced code blocks.
- GFM table rendering with Unicode-aware column alignment.
- Interactive in-document search (`/query`, `n`/`N` to jump matches).
- Toggleable Table of Contents sidebar (`t`) to jump directly to headings.
- Pipe input via `stdin` (`cat README.md | nody`) and live reload on file changes.
- User configuration (`~/.config/nody/config.toml`) and built-in color themes (dark/light).

### Milestone `v0.3.0` — Terminal Knowledge Base
Goal: Deliver on the full knowledge-base vision.
- Directory mode with a collapsible Markdown file tree sidebar.
- Follow relative links (`[text](./other.md)`) and `[[wiki-link]]` notes with jump history (`Backspace` / `Ctrl+o`).
- Backlinks panel showing notes referencing the active document.
- Quick note creation (`nody new "title"`) and one-key editing in `$EDITOR` (`e`).

---

## 6. Planned Issues for Milestone `v0.1.0`

Each issue maps to **one Git branch** and **one Pull Request**:

1. **`#1` `chore: setup CI/CD, lints, and project documentation`** *(Foundation)*
   - Add `ci.yml`, `release.yml`, `rust-toolchain.toml`, Cargo `[lints]`, and `docs/`.
2. **`#2` `feat(cli): add CLI argument parsing and file loading`**
   - Integrate `clap`, accept `<FILE>`, validate readability/UTF-8 content, return clean exit codes.
3. **`#3` `feat(tui): scaffold terminal session and panic-safe cleanup`**
   - Integrate `ratatui` + `crossterm`, enter alternate screen, render raw text, and guarantee terminal restoration on exit or panic.
4. **`#4` `feat(viewport): add scrolling, keybindings, status bar, and resize`**
   - Support `j/k`, `Up/Down`, `g/G`, `PageUp/PageDown`, status bar with filename and `%` scrolled, and responsive line wrapping.
5. **`#5` `feat(markdown): parse and render core Markdown elements`**
   - Integrate `pulldown-cmark` to transform Markdown events into styled document lines for headings, emphasis, lists, blockquotes, code blocks, and rules.
6. **`#6` `test: add markdown fixtures and snapshot rendering tests`**
   - Create `tests/fixtures/*.md` (empty file, large file, Unicode/emoji, nested lists) and add snapshot tests with `insta`.
7. **`#7` `docs: finalize README with demo and cut v0.1.0 release`**
   - Add screenshots/GIF demo and keybinding reference, update `CHANGELOG.md`, and push tag `v0.1.0` to trigger automated release publishing.

---

## 7. Definition of Done
An issue is ready to close only when all of the following are met:
- [ ] Implementation meets every acceptance criterion in the issue.
- [ ] Unit or integration tests cover new behavior or bug fixes.
- [ ] `cargo fmt --all -- --check` passes.
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` passes.
- [ ] `cargo test --all-targets --all-features` passes across Linux, macOS, and Windows in CI.
- [ ] Pull Request diff has been reviewed and cleanly merged into `main`.
