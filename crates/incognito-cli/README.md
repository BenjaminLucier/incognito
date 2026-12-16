# incognito-cli

[![CI](https://github.com/BenjaminLucier/incognito/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/incognito/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/incognito-cli.svg)](https://crates.io/crates/incognito-cli)
[![GitHub release](https://img.shields.io/github/v/release/BenjaminLucier/incognito)](https://github.com/BenjaminLucier/incognito/releases/latest)
[![MSRV](https://img.shields.io/crates/msrv/incognito-cli)](https://blog.rust-lang.org/releases/)
[![License](https://img.shields.io/crates/l/incognito-cli.svg)](#license)

Redact personal data in text: the `incognito` command.

It reads standard input, or a file given as its argument, and writes the text to standard output
with each finding replaced by a placeholder such as `<EMAIL_ADDRESS>`.

```sh
echo "Mail jane@example.com about card 4111 1111 1111 1111" | incognito
# Mail <EMAIL_ADDRESS> about card <CREDIT_CARD>
```

## Install

**macOS and Linux**, with [Homebrew](https://brew.sh):

```sh
brew install BenjaminLucier/tap/incognito
```

**With Rust**, from [crates.io](https://crates.io/crates/incognito-cli). Rust 1.88 or later is
needed:

```sh
cargo install --locked incognito-cli
```

## Scope

Version 0.0.1 is plaintext only, one-way, and finds email addresses and payment card numbers.
More detectors, structured formats and reversible redaction come later.

## Contributing

See [CONTRIBUTING.md](https://github.com/BenjaminLucier/incognito/blob/main/CONTRIBUTING.md).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
