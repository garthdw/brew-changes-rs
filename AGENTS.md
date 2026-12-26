# Rust coding guidelines

- Prioritize code correctness and clarity. Speed and efficiency are secondary priorities unless otherwise specified.
- Do not write organizational or comments that summarize the code. Comments should only be written in order to explain "why" the code is written in some way in the case there is a reason that is tricky / non-obvious.
- Prefer implementing functionality in existing files unless it is a new logical component. Avoid creating many small files.
- Avoid using functions that panic like `unwrap()`, instead use mechanisms like `?` to propagate errors.
- Be careful with operations like indexing which may panic if the indexes are out of bounds.
- Never silently discard errors with `let _ =` on fallible operations. Always handle errors appropriately:
  - Propagate errors with `?` when the calling function should handle them
  - Use `.log_err()` or similar when you need to ignore errors but want visibility
  - Use explicit error handling with `match` or `if let Err(...)` when you need custom logic
  - Example: avoid `let _ = client.request(...).await?;` - use `client.request(...).await?;` instead
- When implementing async operations that may fail, ensure errors propagate to the UI layer so users get meaningful feedback.
- Never create files with `mod.rs` paths - prefer `src/some_module.rs` instead of `src/some_module/mod.rs`.
- When creating new crates, prefer specifying the library root path in `Cargo.toml` using `[lib] path = "...rs"` instead of the default `lib.rs`, to maintain consistent and descriptive naming (e.g., `main.rs`).
- Avoid creative additions unless explicitly requested
- Use full words for variable names (no abbreviations like "q" for "queue")
- Use variable shadowing to scope clones in async contexts for clarity, minimizing the lifetime of borrowed references.
  Example:
  ```rust
  executor.spawn({
      let task_ran = task_ran.clone();
      async move {
          *task_ran.borrow_mut() = true;
      }
  });
  ```

# Project workflow

- Decisions and follow-ups are recorded on GitHub issues, not in agent memory. Before starting work on an issue, read its comments: decisions recorded there are settled.
- How-tos and conventions belong in this file or a skill, never only in an agent's memory.
- Never rewrite pushed history: no force push, no amending a pushed commit. Restack by merging the base in.
- Every issue gets one type label (`feature`, `bug`, `perf`, `chore`, `docs`, `exploration`, `tracker`); `needs-decision` and `parked` mark status.
- A milestone is a deliverable: something that ships, with a description that says when it's done. It closes when it ships, and its "decisions and order" tracker issue drives it (the `milestone` skill). Ongoing concerns, such as performance, are labels, not milestones.
- Add dependencies with `cargo add` at their latest version.
- The docs in `docs/` follow `docs/contributing/writing-docs.md`. When a change makes a page wrong or incomplete, update the page in the same change.
- How-tos live as skills in `.claude/skills`: `pr`, `release`, `milestone`, `bump-deps`. Read the one that fits before starting.

# Project

`brew-changes` (`brew changes`) is a ratatui TUI that shows the changelog section between the installed and current versions of every outdated Homebrew formula/cask, then upgrades all or one of them. It is a rewrite of the Go version in `../brew-changes`.

## Commands

```sh
just                                               # list the recipes
just check                                         # fmt, clippy with and without `timing`, and tests
just run                                           # the TUI
just validate 100 [-cask]                          # resolution/fetch over real top packages
just validate -outdated
just validate --filter htop --filter zed           # only these (narrows -outdated too)
just run fake [args]                               # the TUI with a fake brew and local fake GitHub
just build-timing                                  # then BREW_CHANGES_TIMING=<file> logs slow steps
just profile                                       # flame graph of a release with symbols; needs cargo-flamegraph
goreleaser release --snapshot --skip=publish --clean   # stages prebuilt/brew-changes-<target>/brew-changes (release.yml builds them)
just docs                                          # lint, link-check and build the docs site; `just docs-serve` previews it
```

The shell is zsh, which doesn't word-split unquoted variables: with `args="--filter a --filter b"`, `just validate $args` gets one argument, so the filter is silently ignored and it validates the default top packages instead. Use an array (`args=(--filter a --filter b)`, then `"${args[@]}"`) or run the command under `bash -c`. Check that the output lists the packages you asked for.

## Architecture

Workspace split into `crates/brew-changes-core` (no UI dependencies), `apps/brew-changes` (the TUI binary), and `apps/validate-changelogs` (dev validation CLI):

- `homebrew` (`crates/brew-changes-core`): `brew outdated`/`brew info` JSON (info batched 50 per call, 8 at once, failing batches bisected), `brew upgrade`.
- `forges::resolve_source` is the single place a changelog source is chosen: the `crates/brew-changes-core/src/changelog_config.json` override, else auto-detecting a GitHub, GitLab (any `gitlab.*` host), Tangled or Codeberg repo into `Source::forge`, an `Arc<dyn Forge>` (`forges/forge.rs` holds the trait and URL splitting; `github.rs` (with the API bases and token), `gitlab.rs`, `tangled.rs`, `codeberg.rs`). A new forge is one impl plus its `detect`, chained in `source.rs`. The app and `validate-changelogs` both use it.
- `forges::Client::fetch`: manual URL, else the repo's changelog file (one root listing), else releases (tags fallback), all through the `Forge` trait (`resolve` first: Tangled needs its repo DID), returning a `Changelog` enum with one variant per outcome. `Client` holds the GitHub API/raw base URLs (`GitHubApi`) so tests point it at `wiremock`.
- `changelog::trim_to_range`, `template` and `version`: heading detection, the per-entry `url`/`version`/`heading` templates, and version/tag matching.
- `ui::app` (`apps/brew-changes`): state plus a pure `update(Message) -> Vec<Effect>`; UI behaviour is tested there without a terminal. It caches each expanded body already framed. `ui::run` executes effects on tokio and feeds results back as `Message`s. `ui::view::lines_in` builds only the visible window from the cached frames; `ui::markdown` renders Markdown with pulldown-cmark.
- `apps/brew-changes/tests/e2e.rs` runs the real binary in a detached tmux session (tmux required) with a `brew` shim on `PATH` and `BREW_CHANGES_GITHUB_API` pointing `Client::new` at a `wiremock` server.

Changelog bodies are fetched lazily on first expand; nothing touches GitHub before the list is shown.
