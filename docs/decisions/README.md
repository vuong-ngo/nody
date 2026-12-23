# Architecture Decisions

This directory stores concise, immutable Architecture Decision Records (ADRs) capturing major technical trade-offs for `nody`.

- Add a new record **only** for meaningful architectural trade-offs (crate stack, storage format, concurrency model, indexing design) — not for routine features or bug fixes.
- Keep each record short (~half a page): **Context**, **Decision**, **Consequences**.
- Never rewrite history: if a decision changes later, add a new numbered file that supersedes the previous one.

## Index

| ID | Decision | Status |
|---|---|---|
| [0001](0001-core-crate-stack.md) | Core CLI, TUI, and Markdown Crate Stack | Accepted |
| [0002](0002-terminal-safety-and-crate-layout.md) | Panic-Safe Terminal Lifecycle, `lib`/`bin` Split, and Locked Builds | Accepted |
