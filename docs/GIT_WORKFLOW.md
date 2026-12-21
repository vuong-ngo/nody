# Git & GitHub Workflow Guide

This guide defines the day-to-day Git workflow for `nody`. It follows **GitHub Flow**, **Conventional Commits**, and **Semantic Versioning (SemVer)** so the repository stays clean, traceable, and easy for contributors to work in.

---

## 1. Core Rules
1. **Keep `main` always green and releasable:** Never commit unfinished work directly to `main`. All changes go through a branch $\rightarrow$ Pull Request $\rightarrow$ passing CI $\rightarrow$ merge.
2. **One issue = one branch = one PR:** Keep PRs focused and small so they are easy to review, test, and revert if needed.
3. **Commit logical units of work:** Each commit should represent a coherent change that compiles cleanly.

---

## 2. Branch Naming Convention

Use `<type>/<short-kebab-case-summary>`:

| Prefix | Purpose | Examples |
|---|---|---|
| `feat/` | New feature | `feat/cli-interface`, `feat/markdown-renderer` |
| `fix/` | Bug fix | `fix/unicode-line-wrap` |
| `refactor/` | Internal code restructuring (no behavior change) | `refactor/extract-viewport-state` |
| `docs/` | Documentation updates | `docs/add-architecture-guide` |
| `test/` | Test additions or fixes | `test/add-markdown-snapshots` |
| `chore/` | Tooling, CI/CD, dependency updates | `chore/ci-and-foundation` |

---

## 3. Commit Message Convention (Conventional Commits)

Format:
```text
<type>(<optional-scope>): <imperative lowercase summary without trailing period>
```

Examples:
- `chore(ci): add GitHub Actions CI and release workflows`
- `docs: add project scope, architecture, and git workflow guides`
- `feat(cli): parse markdown file path argument with clap`
- `fix(tui): restore terminal raw mode on panic`
- `test(markdown): add snapshot tests for nested lists`

> **Tip:** Clean Conventional Commits allow GitHub Releases to generate readable, grouped release notes automatically.

---

## 4. Seven-Step Workflow for Every Issue

### Step 1: Sync `main`
```bash
git switch main
git pull origin main
```

### Step 2: Create a feature branch
```bash
git switch -c feat/cli-interface
```

### Step 3: Implement and inspect changes
```bash
git status          # Check modified and untracked files
git diff            # Review changes line by line before staging
```

### Step 4: Run local quality checks (identical to CI)
```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
```
*(If formatting fails, run `cargo fmt --all` to format automatically.)*

### Step 5: Stage selectively and commit
```bash
git add Cargo.toml src/cli.rs src/lib.rs
git commit -m "feat(cli): add markdown file path parsing"
```

### Step 6: Push and open a Pull Request
```bash
git push -u origin feat/cli-interface
```
On GitHub:
1. Open a Pull Request targeting `main`.
2. Fill out the PR template and link the issue (`Closes #<issue-number>`).
3. Wait for all CI checks (Format, Clippy, Linux/macOS/Windows tests, Release build) to pass.
4. Review the **Files changed** tab carefully.
5. Merge using **Squash and merge** (for noisy work-in-progress commits) or **Rebase and merge** (when commits are already clean).

### Step 7: Clean up local branch
```bash
git switch main
git pull origin main
git branch -d feat/cli-interface
```

---

## 5. GitHub CI/CD Workflows & Branch Protection

### Workflow Overview
- **`.github/workflows/ci.yml`** (*CI*): Runs on pull requests, pushes to `main`, merge groups, manual dispatch, and reusable `workflow_call` from `release.yml`. Runs `Lint, Format & Docs`, cross-platform `Test`, `MSRV Check`, and `Release Build & Package` in parallel, then aggregates them into a single **`CI passed`** gate.
- **`.github/workflows/security.yml`** (*Security*): Runs `cargo-deny` (`deny.toml`) when dependency or policy files change, plus a weekly schedule (Monday 03:00 UTC).
- **`.github/workflows/release.yml`** (*Release*): Triggered by `v*.*.*` tags (or manual dry-run). Validates version/tag metadata, reuses `ci.yml`, builds cross-platform release archives, verifies exact expected artifacts, generates `SHA256SUMS.txt`, and publishes the GitHub Release (only on tag pushes).

### Branch Protection Setup (One-Time)
In GitHub **Settings** $\rightarrow$ **Branches** (or **Rules $\rightarrow$ Rulesets**), add protection for `main`:
- [x] **Require a pull request before merging**
- [x] **Require status checks to pass before merging** — select:
  - `CI passed` *(single required gate covering lint, format, docs, actionlint, tests, MSRV, and release build)*
  - `Dependency & License Audit` *(optional — only triggers when dependency/policy files change or on schedule)*
- [x] **Block force pushes**
- [x] *(Recommended under Settings $\rightarrow$ General)* Enable **Automatically delete head branches** after PRs are merged.

---

## 6. Release Process (Triggers Automated CD)

When all issues in a milestone (e.g., `v0.1.0`) are complete:

1. Verify `version` in `Cargo.toml` matches the target release (e.g., `0.1.0`) and `Cargo.lock` is up to date (`cargo check`).
2. Update `CHANGELOG.md` (move `[Unreleased]` entries under `[0.1.0] - YYYY-MM-DD`) and merge into `main`.
3. Pull the latest `main` and push an **annotated tag**:
   ```bash
   git switch main
   git pull origin main
   git tag -a v0.1.0 -m "Release v0.1.0: Initial Terminal Markdown Viewer MVP"
   git push origin v0.1.0
   ```
4. Pushing `v0.1.0` automatically triggers `.github/workflows/release.yml`, which verifies tests/lints, builds cross-platform binaries, generates `SHA256SUMS.txt`, and publishes the GitHub Release.

---

## 7. Safe Recovery Commands

| Situation | Command |
|---|---|
| Discard unstaged edits in a file | `git restore <file>` |
| Unstage a file added by mistake | `git restore --staged <file>` |
| Edit the last commit message or contents (not yet pushed) | `git commit --amend` |
| Temporarily set aside work-in-progress edits | `git stash push -m "wip"` $\rightarrow$ restore: `git stash pop` |
| Rebase your branch onto the latest `main` | `git fetch origin && git rebase origin/main` |
| Safely undo a commit already merged into `main` | `git revert <commit-hash>` *(never force-reset `main`)* |
