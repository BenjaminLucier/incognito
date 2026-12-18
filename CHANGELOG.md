# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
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
