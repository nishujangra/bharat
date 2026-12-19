use crate::{Error, checksum::verhoeff};

/// An Aadhaar number: 12 digits whose last digit is a Verhoeff check digit.
///
/// A parsed value is **well-formed**: the first digit is 2–9 and the check
/// digit matches. That catches typos. It does not prove the number was issued
/// or belongs to anyone.
///
/// Aadhaar is sensitive personal data, so this type deliberately does not
/// derive `Debug`: printing it must never leak the full number by accident.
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
}
