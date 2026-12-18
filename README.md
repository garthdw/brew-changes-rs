# brew-changes

A Homebrew external command that adds `brew changes`: before you upgrade, see
what actually changed.

`brew outdated` tells you *that* packages are outdated. `brew changes` tells
you *what's in* the update: an interactive list of every outdated formula and
cask, where you can expand any of them in place to read the changelog section
between your installed version and the new one, falling back to GitHub
Releases. Then upgrade everything, or just the one you're looking at.

## Install

```sh
brew install garthdw/tap/brew-changes-rs
```

This installs a prebuilt binary. No Rust toolchain is needed. It conflicts
with the Go `brew-changes` formula, since both provide `brew changes`; switch
between them with `brew unlink brew-changes && brew link brew-changes-rs`.

## Usage

```sh
brew changes
```

Press `Enter` to read a package's changelog, `u` to upgrade it, `a` to upgrade
everything, and `?` for the rest of the keys.

## Documentation

Read it at [docs.dewet.dev/brew-changes-rs](https://docs.dewet.dev/brew-changes-rs/), or here:

- [Review and upgrade](docs/using.md): the keys and options.
- [Configuration](docs/configuration.md): keys, themes and the GitHub token.
- [Changelog sources](docs/changelog-sources.md): where each changelog comes from.
- [Contributing](docs/contributing/_index.md): build, test and release it.
