---
title: Architecture
description: How brew-changes' modules fit together, from Homebrew's list to the rendered changelog.
page_type: concept
weight: 120
---

# Architecture

brew-changes asks Homebrew what's outdated, shows the list at once, and fetches a changelog only when you expand a package. The workspace splits into `crates/brew-changes-core` (with no UI dependencies), `apps/brew-changes` (the TUI binary), and `apps/validate-changelogs` (the validation tool).

```mermaid
flowchart LR
  homebrew[homebrew<br>brew outdated, brew info] --> resolve[forges::resolve_source]
  config[config<br>changelog_config.json] --> resolve
  resolve --> fetch[forges::Client::fetch]
  fetch --> trim[changelog, template, version<br>trim to the version range]
  trim --> ui[ui<br>list and Markdown]
```

## Modules

| Module | Holds |
|--------|-------|
| `homebrew` | Runs `brew outdated` and `brew info` for their JSON, and `brew upgrade`. It asks `brew info` about 50 packages a call, 8 calls at once, and splits a batch that fails. |
| `forges` | `resolve_source`, the one place that chooses a package's changelog source, and `Client::fetch`, which fetches it. |
| `changelog`, `template`, `version` | Finding version headings, filling in the templates of `changelog_config.json`, and matching versions to headings and tags. |
| `config` | Reads `changelog_config.json`, the list of known packages. |
| `ui` | The interface. |
| `timing` | Logs slow steps to the file in `BREW_CHANGES_TIMING`, when built with the `timing` feature. |

## Forges

A forge is a site that hosts repositories, such as GitHub. Each is an implementation of the `Forge` trait in `forges/forge.rs`, with a `detect` that recognises its URLs: `github.rs`, `gitlab.rs`, `tangled.rs` and `codeberg.rs`. `forges/source.rs` chains the `detect` functions, so a new forge is one implementation and one more link in the chain.

`Client::fetch` tries the source's URL, then the repository's changelog file, then its releases, then its tags. It calls the forge's `resolve` first, because Tangled needs the repository's DID. It returns a `Changelog`, with one variant for each outcome. `Client` holds the GitHub API and raw content URLs, so tests point it at a `wiremock` server.

## Interface

`ui::app` holds the state, and a pure `update(Message) -> Vec<Effect>`, so tests check the interface's behaviour without a terminal. `ui::run` carries out each effect on tokio and sends its result back as a message.

`ui::app` keeps each expanded changelog already laid out. `ui::view::lines_in` builds only the rows on screen from that cache, and `ui::markdown` renders Markdown with pulldown-cmark.
