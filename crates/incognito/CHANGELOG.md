# Changelog

All notable changes to this crate are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.1] - 2026-12-16

### Added

- `Engine`, `Detector`, `Finding`, `EntityType`, `Span` and `Strategy`.
- `EMAIL_ADDRESS` and `CREDIT_CARD` detectors, with Luhn, prefix and length checks for cards.
- `Replace` and `Redact` one-way strategies, and deterministic overlap resolution.
