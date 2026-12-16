# incognito

[![CI](https://github.com/BenjaminLucier/incognito/actions/workflows/ci.yml/badge.svg)](https://github.com/BenjaminLucier/incognito/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/incognito.svg)](https://crates.io/crates/incognito)
[![docs.rs](https://img.shields.io/docsrs/incognito)](https://docs.rs/incognito)
[![MSRV](https://img.shields.io/crates/msrv/incognito)](https://blog.rust-lang.org/releases/)
[![License](https://img.shields.io/crates/l/incognito.svg)](#license)

Detect and redact personal data in free text.

`incognito` runs detectors over a string, returns scored `Finding`s with byte spans, and replaces
or removes what it found. Version 0.0.1 finds email addresses and payment card numbers and redacts
plaintext one way.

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

Add your own detector with `Engine::with_detector`; implement `Detector` and return `Finding`s
with byte spans into the text. Overlapping findings go to the highest score, then the longest
span, then the detector registered first.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
