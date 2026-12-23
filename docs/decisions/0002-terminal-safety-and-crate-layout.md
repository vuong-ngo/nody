# 0002: Panic-Safe Terminal Lifecycle, `lib`/`bin` Split, and Locked Builds

- **Status:** Accepted
- **Date:** 2026-12-23

## Context
Terminal applications that enable raw mode and an alternate screen can leave a user's shell unusable if they exit unexpectedly via error or panic. End-user binaries also need reproducible builds across local machines, CI, and releases, as well as ergonomic integration testing.

## Decision
1. **Terminal safety:** Encapsulate raw mode and alternate-screen lifecycle inside an RAII guard (`TerminalSession` implementing `Drop`) paired with a panic hook that restores the terminal before printing panic output.
2. **Crate layout:** Keep `src/main.rs` as a thin binary entry point and place application modules under `src/lib.rs` so `tests/` can test public APIs directly.
3. **Reproducible builds & safety:** Commit `Cargo.lock`, enforce `--locked` in CI/CD, and enforce `unsafe_code = "forbid"` in `Cargo.toml`.

## Consequences
- **Pros:** The terminal is always restored safely even on panics; integration and snapshot tests run cleanly against `nody` as a library; CI and release binaries build against identical dependency versions.
- **Trade-offs:** Dependency changes require updating and committing `Cargo.lock`; APIs exercised by `tests/` must be exposed cleanly from `src/lib.rs`.
