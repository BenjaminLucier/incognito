# Getting started

## Install

The command, with [Homebrew](https://brew.sh) on macOS and Linux:

```sh
brew install BenjaminLucier/tap/incognito
```

Or with Rust 1.94 or later:

```sh
cargo install --locked incognito
```

The library, without the command's dependencies:

```sh
cargo add incognito --no-default-features
```

That leaves out phone numbers too, which come from a `phone` feature that adds about 70 crates.
Add `--features phone` for them.

Detection can be tuned by operating mode, thresholds, detector/entity weights and config files;
see [Configuration](configuration.md).

For pure-Rust transformer token classification, enable the optional `embedding` feature
(`--features embedding`); its model weights are downloaded explicitly with
`incognito models download <id>` and are not included in the binary. See
[Embedding models](embedding.md).

## The command

It reads standard input, or a file given as its argument, and writes the redacted text to standard
output. Each finding is replaced with its entity type:

```sh
echo "Mail jane@example.com about card 4111 1111 1111 1111" | incognito
incognito notes.txt
```

The first prints `Mail <EMAIL_ADDRESS> about card <CREDIT_CARD>`.

## The library

```rust,ignore
{{#rustdoc_include ../../examples/quickstart.rs:redact}}
```

Next: [redacting text](redacting.md).
