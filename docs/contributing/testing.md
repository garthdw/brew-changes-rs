---
title: Testing
description: The tests, and how to try a change against fake and real outdated packages.
page_type: guide
weight: 10
---

# Testing

## Tests

`just test` runs three kinds of test:

- **Unit tests** beside the code. The interface's are in `ui::app`, which tests behaviour by sending messages to `update`, with no terminal.
- **Fetching tests**, which point `Client` at a [wiremock](https://crates.io/crates/wiremock) server in place of GitHub.
- **End-to-end tests** in `apps/brew-changes/tests/e2e.rs`. They run the real binary in a detached tmux session, with a fake `brew` on `PATH` and `BREW_CHANGES_GITHUB_API` pointing at a wiremock server.

## Try the interface

To try a change when nothing on your machine is out of date, run the app against a fake `brew` and a local fake GitHub:

```sh
just run fake
```

It shows a package for each kind of changelog: a changelog file, releases, a cask, an HTML page and a package with no source. The comment in `scripts/run-with-fake-brew.sh` lists them, and the variables that make upgrades fail, take longer, or hit GitHub's rate limit.

To see real outdated packages, `scripts/downgrade-for-testing.sh` installs an older version of each formula in its `DOWNGRADES` list, or of the ones you name from it. Run `brew upgrade FORMULA` afterwards to restore each one.

## Check real changelogs

A change to how brew-changes finds or trims changelogs can fix one package and break others. `validate-changelogs` resolves and fetches the changelogs of real packages, and reports where each found part ends:

```sh
just validate 100           # the 100 most-installed formulae
just validate 100 -cask     # the 100 most-installed casks
just validate -outdated     # this machine's outdated packages
just validate --filter htop --filter zed
```

Run it on `main` and on your branch, and compare the two.

## Measure

To find slow steps, build with the `timing` feature and name a log file:

```sh
just build-timing
BREW_CHANGES_TIMING=timing.log target/release/brew-changes
```

For a profile, run `just profile`, which builds a release binary with symbols and records a flame graph. It needs [flamegraph](https://github.com/flamegraph-rs/flamegraph): `cargo install flamegraph`.
