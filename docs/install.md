---
title: Install
description: Install brew-changes from the tap, and switch between it and the Go version.
page_type: guide
weight: 10
---

# Install

brew-changes runs on macOS (Apple silicon) and Linux (arm64 and x86-64), and needs [Homebrew](https://brew.sh).

1. Install the prebuilt binary from the tap. You don't need Rust.

   ```sh
   brew install garthdw/tap/brew-changes-rs
   ```

2. Check that Homebrew finds the command:

   ```sh
   brew changes --version
   ```

## Switch from the Go version

The Go `brew-changes` formula also provides `brew changes`, so the two conflict. To switch to this one, unlink the other:

```sh
brew unlink brew-changes && brew link brew-changes-rs
```

## Raise the GitHub rate limit

Without a token, GitHub allows 60 requests an hour, which runs out when you read many changelogs. If you signed in to `gh`, brew-changes uses its token. Otherwise set `GITHUB_TOKEN` or `GH_TOKEN`, as [Configuration](configuration.md#github-token) describes.
