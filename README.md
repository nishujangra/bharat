# bharat

Offline validation for Indian identifiers in Rust.

- Zero dependencies
- `no_std`, no heap allocation
- Parsed types instead of booleans: once you hold a `Pan`, it is well-formed

> **Status:** early development. Until 1.0, minor versions may change the API.

## Install

```sh
cargo add bharat
```

Or in `Cargo.toml`:

```toml
[dependencies]
bharat = "0.1"
```

Minimum supported Rust version (MSRV): **1.85**.

## Example

```rust
use bharat::{HolderType, Ifsc, Pan};

fn main() -> Result<(), bharat::Error> {
    // `parse_lenient` accepts what people type: lowercase, spaces, hyphens.
    let pan = Pan::parse_lenient("abcpe 1234f")?;
    assert_eq!(pan.as_str(), "ABCPE1234F");
    assert!(matches!(pan.holder_type(), HolderType::Individual));

    // `parse` is strict: the exact format only.
    let ifsc = Ifsc::parse("ABCD0123456")?;
    assert_eq!(ifsc.bank_code(), "ABCD");
    assert_eq!(ifsc.branch_code(), "123456");

    // Errors say what is wrong and where.
    let err = Pan::parse("ABCXE1234F").unwrap_err();
    println!("{err}"); // unknown PAN holder type 'X'

    Ok(())
}
```

More in [`examples/`](examples/): `cargo run --example pan -- "abcpe 1234f"`.

## Supported identifiers

| Identifier | Type   | What is checked                          | Since |
|------------|--------|------------------------------------------|-------|
| PAN        | `Pan`  | Format, holder type (4th character)      | 0.1   |
| IFSC       | `Ifsc` | Format, bank code, branch code           | 0.1   |
| Aadhaar    | `Aadhaar` | Format, first digit 2–9, Verhoeff check digit | 0.2 |
| GSTIN      | —      | Format, state code, mod-36 check digit   | planned |

Every type has strict `parse`, forgiving `parse_lenient`, and implements
`FromStr`, `TryFrom<&str>`, `Display` and `Hash`. `Pan` and `Ifsc` also have
`as_str()`, `AsRef<str>` and `Borrow<str>`; `Aadhaar` deliberately does not
(see below).

### Aadhaar is masked

Aadhaar is sensitive personal data, so the full number never ends up in logs
by accident. `Display` and `Debug` show only the last 4 digits:

```rust
use bharat::Aadhaar;

let a = Aadhaar::parse_lenient("2345 6789 0124").unwrap();
assert_eq!(a.to_string(), "XXXX XXXX 0124");
assert_eq!(format!("{a:?}"), r#"Aadhaar("XXXX XXXX 0124")"#);

// The full number only when you ask for it by name.
assert_eq!(a.expose(), "234567890124");
assert_eq!(a.last4(), "0124");
```

## `no_std`

The crate is `#![no_std]` and never allocates. To use it without the standard
library, turn off default features:

```toml
[dependencies]
bharat = { version = "0.1", default-features = false }
```

## Well-formed, not verified

This crate checks that an ID **looks right**: correct length, correct characters in
each position and, where the ID has one, a matching check digit. That catches typos.

Aadhaar's last digit is a Verhoeff check digit, and it is verified. PAN and IFSC
have no public check digit, so for them only the format is checked.

It **cannot** tell you whether the ID was actually issued, is still active, or belongs
to a particular person or business. Only government or bank services can confirm that.

Everything runs offline. Nothing is sent anywhere.

## References

The rules come from official sources.

**PAN** (Income Tax Department):

- [FAQs on PAN](https://www.incometaxindia.gov.in/documents/d/guest/faqs-on-permanent-account-number):
  holder-type codes (4th character) and the 0001–9999 number range
- [How PAN is formed](https://wm.incometaxindia.gov.in/w/how-pan-is-formed-and-how-it-gets-its-unique-identity-):
  the layout, character by character
- [Income Tax Mumbai, PAN FAQs](https://www.incometaxmumbai.gov.in/pan/faqs/):
  the structure character by character, with an example PAN

PAN's 10th character is a check letter, but its algorithm has never been published,
so PAN is validated by format only.

**Aadhaar** (UIDAI):

- [Standard Protocol for Seeding Aadhaar Numbers, v1.1, June 2015](https://archive.org/details/aadhaar_seeding_june_2015_v1.1)
  (archived copy): "Aadhaar number will always consist of 12 digits", "cannot
  start with 0 & 1", and structural validity "should be checked by use of
  Verhoeff algorithm"
- [A UID Numbering Scheme](https://archive.org/details/A_UID_Numbering_Scheme)
  (archived copy): why UIDAI chose the Verhoeff check digit
- [Verhoeff algorithm](https://en.wikipedia.org/wiki/Verhoeff_algorithm): the
  tables, as linked from the UIDAI protocol
- [Check Aadhaar validity](https://myaadhaar.uidai.gov.in/check-aadhaar-validity):
  UIDAI's online service, the only way to know whether a number was actually issued

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
