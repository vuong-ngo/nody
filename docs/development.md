# Development & Repository Workflow

This document defines the engineering rules, Git workflow, CI/CD gates, and release process enforced on `nody`.

---

## 1. Repository Rules (`main` Protection)

`nody` follows **GitHub Flow** with a single protected long-lived branch (`main`):

- **Protected `main` (GitHub Ruleset):**
  - Direct pushes, deletions, and force pushes to `main` are blocked.
  - Every change must arrive through a Pull Request.
  - The **`CI`** status check must pass before merging.
- **Clean linear history:**
  - **Squash and merge** is the default merge method (using the PR title as the commit message) so each PR becomes one clear commit on `main`.
  - Head branches are automatically deleted after merging.

---

## 2. Branching & Commit Conventions

### Branch Naming
Create short-lived branches from `main` named after **what changes in the codebase** (never generic plan labels):

| Prefix | Use For | Examples |
|---|---|---|
| `feat/` | New user-facing feature | `feat/cli-args`, `feat/tui-shell` |
| `fix/` | Bug fix | `fix/unicode-line-wrap` |
| `refactor/` | Internal restructuring (no behavior change) | `refactor/viewport-state` |
| `test/` | Tests and fixtures | `test/markdown-snapshots` |
| `docs/` | Documentation updates | `docs/initial-docs` |
| `ci/` | GitHub Actions / automation changes | `ci/group-dependabot` |
| `chore/` | Tooling, dependencies, maintenance | `chore/rust-tooling` |

### Commit & PR Titles (Conventional Commits)
```text
<type>(<optional-scope>): <imperative lowercase summary>
```
Examples:
- `feat(cli): parse markdown file path and validate input`
- `fix(tui): restore raw mode when terminal panics`
- `docs: organize initial project documentation`

---

## 3. Standard Issue-to-Merge Loop

1. Pick or open one focused **GitHub Issue** (attached to the active Milestone, e.g. `v0.1.0`).
2. Sync `main` and create a branch:
   ```bash
   git switch main && git pull origin main
   git switch -c feat/cli-args
   ```
3. Implement the change with tests and run the exact local CI checks:
   ```bash
   cargo fmt --all -- --check
   cargo clippy --locked --all-targets --all-features -- -D warnings
   cargo test --locked --all-features
   cargo build --release --locked
   ```
4. Review `git diff`, commit cleanly, push, and open a Pull Request referencing the issue (`Closes #<issue>`).
5. Once `CI` is green and the diff is reviewed, **Squash and merge**, then clean up locally:
   ```bash
   git switch main && git pull origin main && git fetch --prune
   git branch -D feat/cli-args
   ```

---

## 4. CI/CD Pipelines

- **`.github/workflows/ci.yml` (`CI`):** Runs on pushes to `main`, pull requests, and manual dispatch. Enforces `rustfmt`, `clippy --locked -D warnings`, `cargo test --locked --all-features` (unit, integration, and doctests), and `cargo build --release --locked`.
- **`.github/workflows/release.yml` (`Release`):** Triggered only when pushing a SemVer tag (`v*.*.*`). Verifies the tag matches `Cargo.toml`, reruns checks, builds Linux/macOS/Windows release archives, generates `SHA256SUMS.txt`, and publishes a GitHub Release.
- **`.github/dependabot.yml`:** Checks Cargo and GitHub Actions updates weekly.

---

## 5. Release Checklist

1. Ensure all issues in the target Milestone are closed.
2. Confirm `version` in `Cargo.toml` and `Cargo.lock` (`cargo check`), and move `[Unreleased]` notes in `CHANGELOG.md` under `[X.Y.Z] - YYYY-MM-DD`.
3. Merge the release prep PR into `main`, pull `main`, and push an annotated tag:
   ```bash
   git tag -a v0.1.0 -m "Release v0.1.0"
   git push origin v0.1.0
   ```
