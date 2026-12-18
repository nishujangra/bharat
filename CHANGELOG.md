# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
- `Pan`: strict `parse` and `parse_lenient`, `holder_type()`, `name_initial()`, `as_str()`
- `HolderType`: the 10 PAN holder codes
- `Pan` implements `FromStr`, `TryFrom<&str>`, `Display`, `AsRef<str>`, `Borrow<str>`, `Hash`

### Added

- Project setup: `bharat` crate, `no_std` library skeleton.
- Dual license: MIT or Apache-2.0.
- README with the "well-formed, not verified" scope and official PAN references.
- `Error` type: `InvalidLength`, `InvalidChar`, `InvalidHolderType`. Implements
  `Display` and `core::error::Error`, and is `#[non_exhaustive]`.
- CI: fmt, clippy, tests, `no_std` build on `thumbv6m-none-eabi`, and an MSRV (1.85) build.
