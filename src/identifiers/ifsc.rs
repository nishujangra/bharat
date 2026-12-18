use core::{
    borrow::Borrow,
    fmt,
    hash::{Hash, Hasher},
    str::FromStr,
};

use crate::{Error, normalize::normalize};

/// A well-formed IFSC (Indian Financial System Code).
///
/// An IFSC has 11 characters in the pattern `AAAA0BBBBBB`: a 4-letter bank
/// code, a `0` reserved by RBI, and a 6-character branch code (letters or
/// digits).
///
/// Holding an `Ifsc` means the input passed the format checks. It does **not**
/// mean the branch exists: only RBI or the bank can confirm that. IFSC has no
/// check digit, so only the format is checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ifsc([u8; 11]);

impl Ifsc {
    /// Parses an IFSC in its exact form: 11 uppercase characters, no spaces.
    ///
    /// ```
    /// use bharat::{Error, Ifsc};
    ///
    /// assert!(Ifsc::parse("ABCD0123456").is_ok());
    /// assert_eq!(Ifsc::parse("ABCD1123456").err(), Some(Error::InvalidChar { pos: 4, found: '1' }));
    /// ```
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidLength`] if the input is not 11 bytes long.
    /// - [`Error::InvalidChar`] if a character is wrong for its position,
    ///   including lowercase letters, spaces, and anything but `0` at
    ///   position 4.
    pub fn parse(s: &str) -> Result<Self, Error> {
        let b = s.as_bytes();
        if b.len() != 11 {
            return Err(Error::InvalidLength {
                expected: 11,
                found: b.len(),
            });
        }

        for (idx, byte) in b.iter().enumerate() {
            let ok = match idx {
                0..=3 => byte.is_ascii_uppercase(),
                4 => *byte == b'0',
                _ => byte.is_ascii_uppercase() || byte.is_ascii_digit(), // as rest are 5..=10
            };

            if !ok {
                // Every byte before `idx` passed, so it was ASCII: the byte
                // index equals the char index, and `nth` finds the bad char.
                let found = s.chars().nth(idx).unwrap_or(char::REPLACEMENT_CHARACTER);
                return Err(Error::InvalidChar { pos: idx, found });
            }
        }
        Ok(Ifsc(b.try_into().unwrap()))
    }

    /// Parses an IFSC typed by a person: cleans the input first, then runs
    /// the same checks as [`Ifsc::parse`].
    ///
    /// Cleaning trims the ends, removes spaces and hyphens, and uppercases
    /// letters. It only fixes how the IFSC is written: a wrong IFSC still fails.
    ///
    /// ```
    /// use bharat::Ifsc;
    ///
    /// let ifsc = Ifsc::parse_lenient(" abcd-0123 456 ").unwrap();
    /// assert_eq!(ifsc.as_str(), "ABCD0123456");
    /// ```
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidLength`] if the cleaned input is not 11 characters.
    /// - [`Error::InvalidChar`] if a character is non-ASCII or wrong for its
    ///   position. `pos` counts characters after cleaning.
    pub fn parse_lenient(s: &str) -> Result<Self, Error> {
        let buff: [u8; 11] = normalize(s)?;
        let cleaned = core::str::from_utf8(&buff).expect("normalize outputs ASCII");
        Self::parse(cleaned)
    }

    /// Returns the IFSC as a string slice, e.g. `"ABCD0123456"`.
    ///
    /// ```
    /// use bharat::Ifsc;
    ///
    /// let ifsc = Ifsc::parse("ABCD0123456").unwrap();
    /// assert_eq!(ifsc.as_str(), "ABCD0123456");
    /// ```
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.0).expect("IFSC holds only ASCII")
    }

    /// Returns the 4-letter bank code, e.g. `"ABCD"` for `ABCD0123456`.
    ///
    /// ```
    /// use bharat::Ifsc;
    ///
    /// let ifsc = Ifsc::parse("ABCD0123456").unwrap();
    /// assert_eq!(ifsc.bank_code(), "ABCD");
    /// ```
    pub fn bank_code(&self) -> &str {
        &self.as_str()[0..4]
    }

    /// Returns the 6-character branch code, e.g. `"123456"` for `ABCD0123456`.
    ///
    /// ```
    /// use bharat::Ifsc;
    ///
    /// let ifsc = Ifsc::parse("ABCD0123456").unwrap();
    /// assert_eq!(ifsc.branch_code(), "123456");
    /// ```
    pub fn branch_code(&self) -> &str {
        &self.as_str()[5..11]
    }
}

/// Same as [`Ifsc::parse`] (strict), so `"ABCD0123456".parse::<Ifsc>()` works.
impl FromStr for Ifsc {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        Self::parse(s)
    }
}

/// Same as [`Ifsc::parse`] (strict), so `Ifsc::try_from("ABCD0123456")` works.
impl TryFrom<&str> for Ifsc {
    type Error = Error;

    fn try_from(s: &str) -> Result<Self, Error> {
        Self::parse(s)
    }
}

/// Prints the plain IFSC, e.g. `ABCD0123456`.
impl fmt::Display for Ifsc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `pad` (not `write_str`) so width and alignment work: `{:>14}`.
        f.pad(self.as_str())
    }
}

/// Lets an `Ifsc` be passed to functions that take `impl AsRef<str>`.
/// Same as [`Ifsc::as_str`].
impl AsRef<str> for Ifsc {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// Lets an `Ifsc` be looked up by a plain `&str`, e.g. `map.get("ABCD0123456")`
/// on a `HashMap<Ifsc, _>`.
impl Borrow<str> for Ifsc {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

/// Hashes an `Ifsc` exactly like its `&str` form.
///
/// Written by hand on purpose: a derived `Hash` would hash the bytes
/// differently from `str`, and lookups by `&str` would silently fail.
impl Hash for Ifsc {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.as_str().hash(h)
    }
}

#[cfg(test)]
mod tests {
    use super::Ifsc;
    use crate::Error;

    #[test]
    fn valid_ifsc() {
        assert!(Ifsc::parse("ABCD0123456").is_ok());
        assert!(Ifsc::parse("ABCD0XYZ123").is_ok());
    }

    #[test]
    fn fifth_char_must_be_zero() {
        assert_eq!(
            Ifsc::parse("ABCD1123456").err(),
            Some(Error::InvalidChar { pos: 4, found: '1' })
        );
    }

    #[test]
    fn bank_and_branch_code() {
        let ifsc = Ifsc::parse("ABCD0123456").unwrap();
        assert_eq!(ifsc.bank_code(), "ABCD");
        assert_eq!(ifsc.branch_code(), "123456");
    }

    #[test]
    fn lenient_accepts_lowercase_and_spaces() {
        let ifsc = Ifsc::parse_lenient(" abcd 0123-456 ").unwrap();
        assert_eq!(ifsc.as_str(), "ABCD0123456");
    }

    #[test]
    fn strict_rejects_lowercase() {
        assert_eq!(
            Ifsc::parse("abcd0123456").err(),
            Some(Error::InvalidChar { pos: 0, found: 'a' })
        );
    }

    // Fails if `Hash` is ever derived: a derived hash of `[u8; 11]` differs
    // from the hash of `str`, so `get` by `&str` would return `None`.
    #[test]
    fn hashmap_lookup_by_str() {
        let mut map = std::collections::HashMap::new();
        map.insert(Ifsc::parse("ABCD0123456").unwrap(), 1);

        assert_eq!(map.get("ABCD0123456"), Some(&1));
        assert_eq!(map.get("ABCD0123457"), None);
    }
}
