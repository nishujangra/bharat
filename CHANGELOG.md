# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-19

First release: offline, format-only validation for PAN and IFSC.

### Added

- `Pan`: strict `parse` and forgiving `parse_lenient` (trims, removes spaces
  and hyphens, uppercases), plus `as_str()`, `holder_type()` and `name_initial()`.
- `HolderType`: the 10 PAN holder codes, with `from_code()` and `code()`.
- `Ifsc`: strict `parse` and forgiving `parse_lenient`, plus `as_str()`,
  `bank_code()` and `branch_code()`.
- `Pan` and `Ifsc` implement `FromStr`, `TryFrom<&str>`, `Display`,
  `AsRef<str>`, `Borrow<str>` and `Hash`, so a `HashMap<Pan, _>` can be
  looked up by `&str`.
- `Error` type: `InvalidLength`, `InvalidChar`, `InvalidHolderType`. Implements
  `Display` and `core::error::Error`, and is `#[non_exhaustive]`.
- `#![no_std]`, no dependencies, no heap allocation, `#![forbid(unsafe_code)]`.
- Docs with examples on every public item, and `examples/pan.rs` and
  `examples/ifsc.rs`.
- Dual license: MIT or Apache-2.0.

[Unreleased]: https://github.com/nishujangra/bharat/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/nishujangra/bharat/releases/tag/v0.1.0
