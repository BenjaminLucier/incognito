set shell := ["bash", "-euo", "pipefail", "-c"]
set positional-arguments

# List the recipes
default:
    @just --list

# The full gate CI runs: format check, lint, and tests
check: lint test examples book
    cargo fmt --all --check

# Run every example: each checks what the book says about it.
examples:
    for example in examples/*.rs; do cargo run --quiet --all-features --locked --example "$(basename "$example" .rs)" > /dev/null; done

# Build the book into docs/book. `mdbook serve docs --open` previews it as you edit.
book:
    mdbook build docs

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
