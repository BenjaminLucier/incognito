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

One crate is both the library and the command, which is its default `cli` feature. A program that
only uses the library turns it off and doesn't compile clap or the terminal crates. The library is
documented on [docs.rs](https://docs.rs/incognito).

## Use

The command reads standard input, or a file given as its argument, and writes the redacted text
to standard output:

```sh
incognito notes.txt
echo "Mail jane@example.com about card 4111 1111 1111 1111" | incognito
# Mail <EMAIL_ADDRESS> about card <CREDIT_CARD>
```

From Rust:

```rust
use incognito::{Engine, Strategy};

let engine = Engine::new();
let text = "Mail jane@example.com about card 4111 1111 1111 1111.";
let cleaned = engine.redact(text, &Strategy::Replace);
assert_eq!(cleaned, "Mail <EMAIL_ADDRESS> about card <CREDIT_CARD>.");

let findings = engine.detect(text);
assert_eq!(findings.len(), 2);
assert_eq!(findings[0].entity.as_str(), "EMAIL_ADDRESS");
```

Add your own detector by implementing `Detector` and passing it to `Engine::with_detector`. A
finding is an entity type, a `Span` of byte offsets, a score, and the detector's name; when
findings overlap, the higher score wins, then the longer span, then the one found first.

## Scope

- **Detectors:** `EMAIL_ADDRESS` (pattern), `CREDIT_CARD` (pattern, Luhn check, prefix and
  length), `IBAN_CODE` (country length and mod-97
  check; capitals only) and `IP_ADDRESS` (IPv4 and IPv6, with a `/24` or `%eth0` suffix; a
  four-part version number looks the same as IPv4 and is redacted too). More detectors
  land in batches in later releases.
- **Strategies:** `Replace` (`<ENTITY_TYPE>`) and `Redact` (remove). Both are one-way.
- **Input:** plaintext only. Structured formats, names and addresses, consistent pseudonyms, and
  reversible redaction are not in this version.

## Acknowledgements

Detector behaviour is guided by [Microsoft Presidio](https://github.com/microsoft/presidio) (MIT).
`incognito` is an independent Rust implementation, not a port, and is not affiliated with
Microsoft.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks CI runs and how to propose a detector.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
