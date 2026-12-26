set positional-arguments

# List the recipes
default:
    @just --list --unsorted

# Run what CI runs on the code
check:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo clippy --all-targets --features timing -- -D warnings
    cargo test

# Format the code
fmt:
    cargo fmt

# Run the tests, such as `just test -p brew-changes-core`; needs tmux
test *args:
    cargo test "$@"

# Build the workspace, such as `just build --release`
build *args:
    cargo build "$@"

# Run brew-changes, or with `fake` first, against a fake brew and GitHub, such as `just run fake --theme "Solarized (light)"`
run *args:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ "${1:-}" = fake ]; then
        shift
        scripts/run-with-fake-brew.sh "$@"
    else
        cargo run --bin brew-changes -- "$@"
    fi

# Find and fetch the changelogs of real packages, such as `just validate 100 -cask`, `-outdated` or `--filter htop`
validate *args:
    cargo run --bin validate-changelogs -- "$@"

# Lint the docs, check their links and build the site
docs:
    scripts/docs

# Preview the docs at http://localhost:1313/brew-changes-rs/
docs-serve:
    scripts/docs serve

# Build a release that logs its slow steps to the file in $BREW_CHANGES_TIMING
build-timing:
    cargo build --release --bin brew-changes --features timing

# Build a release with symbols and record a flame graph of it
profile *args:
    cargo flamegraph --profile profiling --bin brew-changes -- "$@"

# Install brew-changes from this checkout
install:
    cargo install --path apps/brew-changes --locked
