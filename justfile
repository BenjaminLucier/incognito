set shell := ["bash", "-euo", "pipefail", "-c"]
set positional-arguments

# List the recipes
default:
    @just --list

# The full gate CI runs: format check, lint, and tests
check: lint test
    cargo fmt --all --check

# Format everything
fmt:
    cargo fmt --all

# Formatters, linters, type checkers and dependency checks
lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
    cargo clippy --all-targets --no-default-features --locked -- -D warnings
    cargo deny --locked check bans licenses sources
    cargo deny --locked check advisories

# Unit and integration tests, and doc tests
test:
    cargo nextest run --workspace --all-features --locked --lib --bins --no-tests=pass
    cargo test --doc --workspace --all-features --locked
    cargo nextest run --workspace --all-features --locked --test '*' --no-tests=pass
