---
name: bump-deps
description: Upgrade brew-changes' Rust toolchain, crates, and GitHub Actions, report what changed upstream, verify against real packages, and open a PR. Use for /bump-deps or any request to bump, upgrade or update dependencies or the toolchain in this repo.
---

# Bump dependencies

Run these phases in order, and keep the user posted after each one.

Dependabot opens weekly grouped PRs for crates, Actions and the toolchain (`.github/dependabot.yml`). A full bump supersedes them: list the open ones first (`gh pr list --author app/dependabot`), and close any still open once the bump merges.

## 1. Start

- Require a clean tree. `git fetch origin`, then branch from `origin/HEAD` as `deps/YYYY-MM-DD`.
- Record the current versions: `rust-toolchain.toml` and `[workspace.dependencies]` in `Cargo.toml`.

## 2. Bump

Each bullet is its own logical change; phase 5 gives the commit order.

- **Toolchain.** Set `rust-toolchain.toml`'s `channel` to the latest stable release (`rustup check` shows it). Fix new clippy lints in their own commit.
- **Crates.** Raise each version in `Cargo.toml` to its latest release (`cargo info <crate>` shows it), then `cargo update`. Read a new release's dependencies (`cargo info <crate>@<version>`) when versions must move together, and check `cargo tree -d -e normal` for new duplicates.
- **GitHub Actions.** Update every `uses:` in `.github/` to its latest release, pinned by full commit SHA with a `# vX.Y.Z` comment (`gh api repos/OWNER/REPO/releases/latest`, then `gh api repos/OWNER/REPO/commits/TAG --jq .sha`). Leave the docs workflow's `garthdw/docs-kit` pin to the next bullet.
- **docs-kit.** It pins Hugo, Vale, Hextra and Mermaid for the docs site. Take its latest tag (`git ls-remote --tags https://github.com/garthdw/docs-kit`), run `hugo mod get github.com/garthdw/docs-kit@TAG` in `docs-site/`, and pin `uses:` in `.github/workflows/docs.yml` to that tag's commit. The docs workflow fails when the two differ.
- **Zig** isn't pinned: `release.yml` builds the Linux binaries with `cargo zigbuild` (Zig compiles `aws-lc-sys`'s C against musl), and `setup-zig` with no `version:` takes Zig's latest release. A crate bump can still break that build, so phase 4 checks it.

Fix what breaks, following the changelogs.

## 3. Report

For each dependency that moved a minor version or more, read its changelog or diff its source between the two versions, then report:

1. **Breaking for us:** changed or removed APIs brew-changes uses, with the call sites (`rg`, `sem find`).
2. **Behaviour changes** that can change what it fetches or shows while still compiling: above all in `ratatui`, `pulldown-cmark` and the HTTP stack.
3. **New capabilities** it could use: name the API, where it would go, and roughly how big the change is.

Ask with the question tool which new capabilities to take on. Implement them after the bump is committed, as their own commits or issues.

## 4. Verify

- The check line in `AGENTS.md`, including the `--features timing` clippy run. `tests/e2e.rs` needs tmux.
- `cargo run --bin validate-changelogs -- 100` on the branch and on `main`, and compare: a change in how many packages resolve or fetch is a regression unless the report explains it.
- If `aws-lc-sys` or `cargo-zigbuild` moved, build a Linux release binary with `cargo zigbuild --release --bin brew-changes --target x86_64-unknown-linux-musl`.
- Run the TUI with `scripts/run-with-fake-brew.sh` and expand a few changelogs. Say what couldn't be checked.

## 5. Commit and open a PR

In order, each commit focused on one change, with the old and new versions in its body:

1. Toolchain and crates, with the fixes they need.
2. GitHub Actions.

Open the PR listing the version changes (old → new) and anything that changed in behaviour. Then ask whether any capability from phase 3 should become an issue.
