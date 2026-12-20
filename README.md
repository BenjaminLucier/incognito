# incognito

[![CI](https://github.com/BenjaminLucier/incognito/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/incognito/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/incognito.svg)](https://crates.io/crates/incognito)
[![docs.rs](https://img.shields.io/docsrs/incognito)](https://docs.rs/incognito)
[![GitHub release](https://img.shields.io/github/v/release/BenjaminLucier/incognito)](https://github.com/BenjaminLucier/incognito/releases/latest)
[![MSRV](https://img.shields.io/crates/msrv/incognito)](https://blog.rust-lang.org/releases/)
[![License](https://img.shields.io/crates/l/incognito.svg)](#license)

Detect and redact personal data in free text.

`incognito` is a Rust library and command-line tool that finds personal data — an email address,
a payment card number, a bank account number, an IP address — and replaces it with a placeholder
such as `<EMAIL_ADDRESS>`. Detectors produce scored findings with byte spans, and strategies turn
the findings into new text. It does one-way redaction of plaintext: it replaces with the entity
type or removes the data, and never modifies anything it did not find.

## Install

**macOS and Linux**, with [Homebrew](https://brew.sh):

```sh
brew install BenjaminLucier/tap/incognito
```

**With Rust**, from [crates.io](https://crates.io/crates/incognito). Rust 1.88 or later is
needed:

```sh
cargo install --locked incognito
```

For the library, without the command's dependencies:

```sh
cargo add incognito --no-default-features
```

That leaves out phone numbers too, which come from a `phone` feature that adds about 70 crates.
Add `--features phone` for them.

Detection settings can be tuned with operating modes (`high_recall`, `balanced`,
`high_precision`) and per-detector/per-entity thresholds and weights via TOML, `INCOGNITO_*`
environment variables and flags; see
[Configuration](https://benjaminlucier.github.io/incognito/configuration.html).

The optional `--features embedding` adds pure-Rust transformer token-classification via Candle and
Hugging Face tokenizers. Model weights are not included in the binary or crate: download them
explicitly with `incognito models download <id>` after building with the feature. See
[Embedding models](https://benjaminlucier.github.io/incognito/embedding.html) for the pinned
models, cache location, licenses and usage.

One crate is both the library and the command, which is its default `cli` feature. A program that
only uses the library turns it off and doesn't compile clap or the terminal crates. The library is
documented on [docs.rs](https://docs.rs/incognito).

## Use

```sh
echo "Mail jane@example.com about card 4111 1111 1111 1111" | incognito
# Mail <EMAIL_ADDRESS> about card <CREDIT_CARD>
```

```rust
use incognito::{Engine, Strategy};

let cleaned = Engine::new().redact("Mail jane@example.com", &Strategy::Replace);
assert_eq!(cleaned, "Mail <EMAIL_ADDRESS>");
```

It finds email addresses, payment cards, phone numbers, national identity numbers and more.
**[The book](https://benjaminlucier.github.io/incognito/)** lists every detector and covers how
each works, what it misses, and how it compares with
[Microsoft Presidio](https://github.com/microsoft/presidio) and HIPAA Safe Harbor. The API is on
[docs.rs](https://docs.rs/incognito).

Using `incognito` does not make you compliant with any law or standard, and detectors can miss
things.

## Acknowledgements

Detector behaviour is guided by Microsoft Presidio (MIT). `incognito` is an independent Rust
implementation, not a port, and is not affiliated with Microsoft.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks CI runs and how to propose a detector.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
