---
title: Contributing
description: Build brew-changes, run its checks, and find the guides for changing its code and docs.
page_type: overview
weight: 130
---

# Contributing

To build brew-changes, install Rust with [rustup](https://rustup.rs) and [just](https://just.systems) with `brew install just`, then run it from the checkout with `just run`. `just` on its own lists the other commands. Start with [Architecture](../architecture.md) to see how the parts fit together.

Before you send a change, run the checks that CI runs:

```sh
just check
just docs      # when the change touches the docs
```

`just check` checks the formatting, runs Clippy and runs the tests. The end-to-end tests run in tmux, so it needs `tmux`.

- [Testing](testing.md): the tests, and how to try a change against fake and real packages.
- [Add a changelog source](add-a-changelog-source.md): fix a package whose changelog brew-changes can't find or shows wrongly.
- [Writing docs](writing-docs.md): where a page goes, which type it is, and the style every page follows.
- [Glossary](glossary.md): the terms the docs and code use.

## Releasing

Publishing a GitHub release with a `vX.Y.Z` tag runs the [release workflow](https://github.com/garthdw/brew-changes-rs/blob/main/.github/workflows/release.yml). It builds the macOS arm64 and Linux arm64 and x86-64 binaries, attaches them to the release with [GoReleaser](https://goreleaser.com), and updates the formula in `garthdw/homebrew-tap`.
