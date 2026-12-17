# Contributing

Thanks for helping out! Bug reports, ideas and pull requests are welcome.

## Before you start

- **Bugs and small fixes:** a PR is welcome, ideally with a failing test.
- **Detectors:** open an issue first with the entity type, examples that should match and
  examples that must not. Precision matters more than coverage: a redactor that changes ordinary
  text is worse than one that misses a rare format.
- **Features and larger changes:** please open an issue first so we can agree
  on the approach before you spend time on it.
- Keep PRs small and focused, and justify every new dependency.
- By taking part you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).

## The book

The book in `docs/` is published at <https://benjaminlucier.github.io/incognito/> with each
release. A change to what a user sees updates it in the same PR. Building it needs
`cargo install --locked mdbook@0.5.4 mdbook-mermaid@0.17.1 mdbook-katex@0.10.0`.

## Detector behaviour

[Microsoft Presidio](https://github.com/microsoft/presidio) is the guide for what a detector
should find: read its recognizer and tests before writing or changing one. It is not the last
word. Where `incognito` departs from it, say why in the detector's documentation.

## Building

You need Rust 1.88 or later ([rustup](https://rustup.rs)).

```sh
cargo build --workspace
echo "Mail jane@example.com" | cargo run --bin incognito
```

## Checks

CI runs the following, and all must pass:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo nextest run --workspace --all-features --locked --lib --bins --no-tests=pass
cargo test --doc --workspace --all-features --locked
cargo nextest run --workspace --all-features --locked --test '*' --no-tests=pass
cargo deny --locked check bans licenses sources
cargo deny --locked check advisories
cargo check --all-features --locked
cargo doc --no-deps --all-features --locked
cargo publish --dry-run --locked
cargo clippy --all-targets --no-default-features --locked -- -D warnings
mdbook build docs
just examples
```

`cargo nextest` comes from [cargo-nextest](https://nexte.st), `cargo deny` from cargo-deny, and
the MSRV check uses the `rust-version` in `Cargo.toml`. `cargo publish --dry-run` packages the
crate, and the last clippy builds the library without the `cli` feature, as a program using it
does.

## Commit messages and PR titles

Commits follow [Conventional Commits](https://www.conventionalcommits.org/),
since the changelog is generated from them: `feat:` for new behaviour, `fix:`
for bugs, and `docs`, `refactor`, `test`, `perf`, `ci` or `chore` for the
rest. Mark breaking changes with `!`, as in `feat!: ...`.

PRs are squash-merged, so the **PR title** becomes the commit message, and CI
checks that it is a Conventional Commit.

## Who decides

This project is maintained by one person, who reviews every change and makes
the final call on direction. That's a matter of scale, not a closed door: if
you contribute regularly and want a bigger role, such as reviewing, owning a
part of the code or helping steer it, say so in an issue. This section will
change as the project gains maintainers.

## License

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in this project by you shall be licensed under the
project's license (`MIT OR Apache-2.0`), as defined in the Apache-2.0
license, without any additional terms or conditions.
There is no CLA and no sign-off requirement.
