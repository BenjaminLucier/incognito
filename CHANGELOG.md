# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
## [0.0.19](https://github.com/BenjaminLucier/incognito/compare/v0.0.18...v0.0.19) - 2026-12-20

### Added

- Add configurable modes and pure-Rust embedding models ([#54](https://github.com/BenjaminLucier/incognito/pull/54))

## [0.0.18](https://github.com/BenjaminLucier/incognito/compare/v0.0.17...v0.0.18) - 2026-12-19

### Fixed

- Tighten IPv6 labels and support Singapore M FINs ([#52](https://github.com/BenjaminLucier/incognito/pull/52))

## [0.0.17](https://github.com/BenjaminLucier/incognito/compare/v0.0.16...v0.0.17) - 2026-12-19

### Added

- Share analysis context across detectors and passes ([#50](https://github.com/BenjaminLucier/incognito/pull/50))

## [0.0.16](https://github.com/BenjaminLucier/incognito/compare/v0.0.15...v0.0.16) - 2026-12-19

### Added

- Detect German VAT IDs ([#46](https://github.com/BenjaminLucier/incognito/pull/46))
- Detect Italian VAT codes ([#47](https://github.com/BenjaminLucier/incognito/pull/47))
- Detect Indian GSTINs ([#48](https://github.com/BenjaminLucier/incognito/pull/48))

## [0.0.15](https://github.com/BenjaminLucier/incognito/compare/v0.0.14...v0.0.15) - 2026-12-19

### Added

- Detect Finnish personal identity codes ([#40](https://github.com/BenjaminLucier/incognito/pull/40))
- Detect Swedish personal identity numbers ([#41](https://github.com/BenjaminLucier/incognito/pull/41))
- Detect Korean resident registration numbers ([#42](https://github.com/BenjaminLucier/incognito/pull/42))
- Detect Singapore NRIC and FIN numbers ([#43](https://github.com/BenjaminLucier/incognito/pull/43))
- Detect Korean business registration numbers ([#44](https://github.com/BenjaminLucier/incognito/pull/44))

## [0.0.14](https://github.com/BenjaminLucier/incognito/compare/v0.0.13...v0.0.14) - 2026-12-18

### Added

- Detect Indian Aadhaar numbers ([#29](https://github.com/BenjaminLucier/incognito/pull/29))
- Detect Italian fiscal codes ([#30](https://github.com/BenjaminLucier/incognito/pull/30))
- Detect Polish PESEL numbers ([#31](https://github.com/BenjaminLucier/incognito/pull/31))
- Detect Spanish NIFs ([#32](https://github.com/BenjaminLucier/incognito/pull/32))
- Detect UK NHS numbers ([#33](https://github.com/BenjaminLucier/incognito/pull/33))
- Detect Spanish NIEs ([#34](https://github.com/BenjaminLucier/incognito/pull/34))
- Detect Australian business numbers ([#35](https://github.com/BenjaminLucier/incognito/pull/35))
- Detect Australian company numbers ([#36](https://github.com/BenjaminLucier/incognito/pull/36))
- Detect Australian tax file numbers ([#37](https://github.com/BenjaminLucier/incognito/pull/37))
- Detect Australian Medicare numbers ([#38](https://github.com/BenjaminLucier/incognito/pull/38))

### Documentation

- Stop listing every detector in four places ([#28](https://github.com/BenjaminLucier/incognito/pull/28))

## [0.0.13](https://github.com/BenjaminLucier/incognito/compare/v0.0.12...v0.0.13) - 2026-12-18

### Added

- Detect Bitcoin addresses ([#26](https://github.com/BenjaminLucier/incognito/pull/26))

## [0.0.12](https://github.com/BenjaminLucier/incognito/compare/v0.0.11...v0.0.12) - 2026-12-18

### Added

- Detect URLs ([#24](https://github.com/BenjaminLucier/incognito/pull/24))

## [0.0.11](https://github.com/BenjaminLucier/incognito/compare/v0.0.10...v0.0.11) - 2026-12-18

### Added

- Detect UUIDs ([#22](https://github.com/BenjaminLucier/incognito/pull/22))

## [0.0.10](https://github.com/BenjaminLucier/incognito/compare/v0.0.9...v0.0.10) - 2026-12-18

### Added

- Detect phone numbers ([#20](https://github.com/BenjaminLucier/incognito/pull/20))

## [0.0.9](https://github.com/BenjaminLucier/incognito/compare/v0.0.8...v0.0.9) - 2026-12-18

### Added

- Detect US Social Security numbers ([#18](https://github.com/BenjaminLucier/incognito/pull/18))

## [0.0.8](https://github.com/BenjaminLucier/incognito/compare/v0.0.7...v0.0.8) - 2026-12-18

### Added

- Detect MAC addresses ([#16](https://github.com/BenjaminLucier/incognito/pull/16))

## [0.0.7](https://github.com/BenjaminLucier/incognito/compare/v0.0.6...v0.0.7) - 2026-12-18

### Fixed

- Redact the whole of an address with an apostrophe or non-ASCII letters ([#14](https://github.com/BenjaminLucier/incognito/pull/14))

### Documentation

- Add the book ([#13](https://github.com/BenjaminLucier/incognito/pull/13))

## [0.0.6](https://github.com/BenjaminLucier/incognito/compare/v0.0.5...v0.0.6) - 2026-12-17

### Added

- Detect IP addresses ([#11](https://github.com/BenjaminLucier/incognito/pull/11))

## [0.0.5](https://github.com/BenjaminLucier/incognito/compare/v0.0.4...v0.0.5) - 2026-12-17

### Added

- Detect IBANs ([#7](https://github.com/BenjaminLucier/incognito/pull/7))

## [0.0.4](https://github.com/BenjaminLucier/incognito/compare/v0.0.3...v0.0.4) - 2026-12-17

### Fixed

- Redact the whole of an internationalized email domain ([#6](https://github.com/BenjaminLucier/incognito/pull/6))

## [0.0.3](https://github.com/BenjaminLucier/incognito/compare/v0.0.2...v0.0.3) - 2026-12-17

### Fixed

- Find card numbers that sit next to other numbers ([#5](https://github.com/BenjaminLucier/incognito/pull/5))


## [0.0.2](https://github.com/BenjaminLucier/incognito/compare/incognito-v0.0.1...v0.0.2) - 2026-12-17

### Changed

- **Breaking:** The library and the `incognito` command are one crate, `incognito`:
  `cargo install incognito` installs the command, and the library alone is `incognito` with
  `default-features = false`. `incognito-cli` is no longer released. Release tags are
  `v<version>`. ([#2](https://github.com/BenjaminLucier/incognito/pull/2))

## [0.0.1] - 2026-12-16

### Added

- `Engine`, `Detector`, `Finding`, `EntityType`, `Span` and `Strategy`.
- `EMAIL_ADDRESS` and `CREDIT_CARD` detectors, with Luhn, prefix and length checks for cards.
- `Replace` and `Redact` one-way strategies, and deterministic overlap resolution.
- The `incognito` command: redact a file or standard input to standard output, replacing
  findings with `<ENTITY_TYPE>` placeholders (`incognito-cli`).
