# Contributing to `nody`

Thank you for your interest in contributing! This project follows **GitHub Flow** and **Conventional Commits** to keep history clean and changes easy to review. See [docs/development.md](docs/development.md) for the complete repository rules, CI/CD details, and release workflow.

## Branching Workflow

1. Never commit directly to `main`. Keep `main` always green and releasable.
2. Create a short-lived branch from `main` using one of these prefixes:
   - `feat/<short-name>` — new feature
   - `fix/<short-name>` — bug fix
   - `refactor/<short-name>` — code restructuring without behavior change
   - `docs/<short-name>` — documentation updates
   - `test/<short-name>` — adding or fixing tests
   - `chore/<short-name>` — CI/CD, tooling, or dependency maintenance
3. One issue = one branch = one Pull Request. Reference the issue in the PR description (e.g., `Closes #2`).

## Commit Messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

```text
<type>(<optional-scope>): <imperative lowercase summary>
```

Examples:
- `feat(cli): parse markdown file path with clap`
- `fix(tui): restore terminal raw mode on panic`
- `docs: update keybinding reference in README`
- `chore(ci): simplify workflow to a single job`

## Local Checks Before Opening a PR

Run the exact same checks enforced by CI:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo build --release --locked
```

If formatting fails, run `cargo fmt --all` to format automatically.

## Pull Request Expectations

- Keep PRs small and focused on a single concern.
- Fill out the PR template checklist completely.
- Wait for the `CI` check to pass before merging (use **Squash and merge** by default).
- Include unit or integration tests for new behavior and bug fixes.
