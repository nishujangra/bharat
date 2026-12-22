use core::{fmt, str::FromStr};

use crate::{Error, checksum::verhoeff, normalize::normalize};

/// An Aadhaar number: 12 digits whose last digit is a Verhoeff check digit.
///
/// A parsed value is **well-formed**: the first digit is 2–9 and the check
/// digit matches. That catches typos. It does not prove the number was issued
/// or belongs to anyone.
///
/// # Masking
///
/// Aadhaar is sensitive personal data, so the full number must never end up in
/// logs by accident. Both `Display` and `Debug` print it masked, showing only
/// the last 4 digits:
///
/// ```
/// use bharat::Aadhaar;
///
/// let a = Aadhaar::parse("234567890124").unwrap();
/// assert_eq!(a.to_string(), "XXXX XXXX 0124");
/// assert_eq!(format!("{a:?}"), r#"Aadhaar("XXXX XXXX 0124")"#);
///
/// // The full number only when you ask for it by name.
/// assert_eq!(a.expose(), "234567890124");
/// ```
///
/// To read the full number, call [`Aadhaar::expose`]. The name makes that a
/// deliberate choice. [`Aadhaar::last4`] gives the part that is safe to show.
/// For the same reason there is no `as_str`, `AsRef<str>` or `Borrow<str>`:
/// generic code could read the raw number through them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Aadhaar([u8; 12]);

impl Aadhaar {
    /// Parses an Aadhaar number in its exact form: 12 digits, no spaces.
    ///
    /// ```
    /// use bharat::{Aadhaar, Error};
    ///
    /// assert!(Aadhaar::parse("234567890124").is_ok());
    /// assert_eq!(Aadhaar::parse("234567890125").err(), Some(Error::InvalidChecksum));
    /// ```
    ///
    /// # Errors
    ///
    /// Checked in this order:
    ///
    /// - [`Error::InvalidLength`] if the input is not 12 bytes long.
    /// - [`Error::InvalidChar`] if a character is not an ASCII digit,
    ///   including spaces.
    /// - [`Error::InvalidLeadingDigit`] if the number starts with `0` or `1`.
    /// - [`Error::InvalidChecksum`] if the last digit is not the Verhoeff
    ///   check digit of the first 11.
    pub fn parse(s: &str) -> Result<Self, Error> {
        let b = s.as_bytes();

        if b.len() != 12 {
            return Err(Error::InvalidLength {
                expected: 12,
                found: b.len(),
            });
        }

        for (idx, &byte) in b.iter().enumerate() {
            if !byte.is_ascii_digit() {
                return Err(Error::InvalidChar {
                    pos: idx,
                    found: s.chars().nth(idx).unwrap_or(char::REPLACEMENT_CHARACTER),
                });
            }
        }

        if b[0] == b'0' || b[0] == b'1' {
            return Err(Error::InvalidLeadingDigit);
        }

        let adh: [u8; 12] = b.try_into().unwrap(); // length was checked above
        let digits = adh.map(|x| x - b'0');

        if !verhoeff::is_valid(&digits) {
            return Err(Error::InvalidChecksum);
        }

        Ok(Aadhaar(adh))
    }

    /// Parses an Aadhaar number typed by a person: cleans the input first, then
    /// runs the same checks as [`Aadhaar::parse`].
    ///
    /// Cleaning trims the ends and removes spaces and hyphens, so the printed
    /// form `2345 6789 0124` works. It only fixes how the number is written: a
    /// wrong number still fails.
    ///
    /// ```
    /// use bharat::{Aadhaar, Error};
    ///
    /// assert!(Aadhaar::parse_lenient(" 2345 6789 0124 ").is_ok());
    /// assert!(Aadhaar::parse_lenient("2345-6789-0124").is_ok());
    ///
    /// assert_eq!(
    ///     Aadhaar::parse_lenient("2345 6789 012").err(),
    ///     Some(Error::InvalidLength { expected: 12, found: 11 })
    /// );
    /// ```
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidLength`] if the cleaned input is not 12 characters.
    /// - [`Error::InvalidChar`] if a character is non-ASCII or not a digit.
    ///   `pos` counts characters after cleaning.
    /// - [`Error::InvalidLeadingDigit`] if the number starts with `0` or `1`.
    /// - [`Error::InvalidChecksum`] if the last digit is not the Verhoeff
    ///   check digit of the first 11.
    pub fn parse_lenient(s: &str) -> Result<Self, Error> {
        let buf: [u8; 12] = normalize(s)?;
        let cleaned = core::str::from_utf8(&buf).expect("normalize outputs ASCII");
        Self::parse(cleaned)
    }

    /// Returns all 12 digits, e.g. `"234567890124"`.
    ///
    /// The full number is sensitive. This is named `expose` rather than
    /// `as_str` so that reading it is always a deliberate choice: don't log it.
    ///
    /// ```
    /// use bharat::Aadhaar;
    ///
    /// let a = Aadhaar::parse("234567890124").unwrap();
    /// assert_eq!(a.expose(), "234567890124");
    /// ```
    pub fn expose(&self) -> &str {
        core::str::from_utf8(&self.0).expect("Aadhaar holds only ASCII digits")
    }

    /// Returns the last 4 digits, e.g. `"0124"`. Safe to show to the user.
    ///
    /// ```
    /// use bharat::Aadhaar;
    ///
    /// let a = Aadhaar::parse("234567890124").unwrap();
    /// assert_eq!(a.last4(), "0124");
    /// ```
    pub fn last4(&self) -> &str {
        &self.expose()[8..]
    }
}

/// Same as [`Aadhaar::parse`] (strict), so `"234567890124".parse::<Aadhaar>()` works.
impl FromStr for Aadhaar {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        Self::parse(s)
    }
}

/// Same as [`Aadhaar::parse`] (strict), so `Aadhaar::try_from("234567890124")` works.
impl TryFrom<&str> for Aadhaar {
    type Error = Error;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        Self::parse(s)
    }
}

/// Prints the number masked, e.g. `XXXX XXXX 0124`, so it is safe to log.
/// Use [`Aadhaar::expose`] for the full number.
impl fmt::Display for Aadhaar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut buf = *b"XXXX XXXX 0000";
        buf[10..].copy_from_slice(self.last4().as_bytes());
        // `pad` (not `write!`) so width and alignment work, like `Pan`.
        f.pad(core::str::from_utf8(&buf).expect("mask is ASCII"))
    }
}

/// Prints the number masked, e.g. `Aadhaar("XXXX XXXX 0124")`, so `{:?}` in
/// logs and panic messages never leaks the full number.
impl fmt::Debug for Aadhaar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Quotes added by hand: `format_args!` alone prints without them.
        f.debug_tuple("Aadhaar")
            .field(&format_args!("\"{self}\""))
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::Aadhaar;
    use crate::Error;
    use std::format;

    #[test]
    fn valid() {
        let a = Aadhaar::parse("234567890124").unwrap();
        assert_eq!(&a.0, b"234567890124");
    }

    #[test]
    fn wrong_length() {
        assert_eq!(
            Aadhaar::parse("23456789012").err(),
            Some(Error::InvalidLength {
                expected: 12,
                found: 11
            })
        );
        assert_eq!(
            Aadhaar::parse("2345678901245").err(),
            Some(Error::InvalidLength {
                expected: 12,
                found: 13
            })
        );
        assert_eq!(
            Aadhaar::parse("").err(),
            Some(Error::InvalidLength {
                expected: 12,
                found: 0
            })
        );
    }

    #[test]
    fn letter_inside() {
        assert_eq!(
            Aadhaar::parse("2345A7890124").err(),
            Some(Error::InvalidChar { pos: 4, found: 'A' })
        );
    }

    #[test]
    fn space_is_rejected() {
        assert_eq!(
            Aadhaar::parse("2345 6789012").err(),
            Some(Error::InvalidChar { pos: 4, found: ' ' })
        );
    }

    #[test]
    fn leading_zero_or_one() {
        // The leading digit is checked before the checksum.
        assert_eq!(
            Aadhaar::parse("034567890124").err(),
            Some(Error::InvalidLeadingDigit)
        );
        assert_eq!(
            Aadhaar::parse("134567890124").err(),
            Some(Error::InvalidLeadingDigit)
        );
    }

    #[test]
    fn bad_checksum() {
        assert_eq!(
            Aadhaar::parse("234567890125").err(),
            Some(Error::InvalidChecksum)
        );
    }

    #[test]
    fn non_ascii_is_error_not_panic() {
        // 4 Devanagari digits = 12 bytes, so the length check passes.
        assert_eq!(
            Aadhaar::parse("२३४५").err(),
            Some(Error::InvalidChar {
                pos: 0, found: '२'
            })
        );
        // Non-ASCII after ASCII digits: 2 + 3 + 7 = 12 bytes.
        assert_eq!(
            Aadhaar::parse("23४5678901").err(),
            Some(Error::InvalidChar {
                pos: 2, found: '४'
            })
        );
        // Full Devanagari number is 36 bytes.
        assert_eq!(
            Aadhaar::parse("२३४५६७८९०१२४").err(),
            Some(Error::InvalidLength {
                expected: 12,
                found: 36
            })
        );
    }

    #[test]
    fn lenient_accepts_typed_forms() {
        for s in ["2345 6789 0124", "2345-6789-0124", " 234567890124 "] {
            let a = Aadhaar::parse_lenient(s).unwrap();
            assert_eq!(&a.0, b"234567890124", "{s:?}");
        }
    }

    #[test]
    fn lenient_counts_length_after_cleaning() {
        assert_eq!(
            Aadhaar::parse_lenient("2345 6789 012").err(),
            Some(Error::InvalidLength {
                expected: 12,
                found: 11
            })
        );
    }

    #[test]
    fn lenient_still_checks_checksum() {
        assert_eq!(
            Aadhaar::parse_lenient("2345 6789 0125").err(),
            Some(Error::InvalidChecksum)
        );
    }

    #[test]
    fn expose_and_last4() {
        let a = Aadhaar::parse("234567890124").unwrap();
        assert_eq!(a.expose(), "234567890124");
        assert_eq!(a.last4(), "0124");
    }

    #[test]
    fn display_and_debug_are_masked() {
        let a = Aadhaar::parse("234567890124").unwrap();
        assert_eq!(format!("{a}"), "XXXX XXXX 0124");
        assert_eq!(format!("{a:?}"), r#"Aadhaar("XXXX XXXX 0124")"#);
    }

    #[test]
    fn output_never_contains_first_8_digits() {
        let a = Aadhaar::parse("234567890124").unwrap();
        let first8 = &a.expose()[..8];
        for out in [
            format!("{a}"),
            format!("{a:?}"),
            format!("{a:#?}"),
            format!("{a:>20}"),
        ] {
            assert!(!out.contains(first8), "{out:?}");
            // Not even a single leading digit leaks.
            assert!(!out.contains("2345"), "{out:?}");
        }
    }
}
