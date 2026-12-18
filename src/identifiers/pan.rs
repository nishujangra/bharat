use core::{
    borrow::Borrow,
    fmt,
    hash::{Hash, Hasher},
    str::FromStr,
};

use crate::{Error, normalize::normalize};

/// This is enum for the HolderType value in PAN Card Number
///
/// The 4th character of a PAN says what kind of holder it belongs to.
/// For example, in `ABCPE1234F` the 4th character is `P`, an individual.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum HolderType {
    /// `P`: an individual person.
    Individual,
    /// `C`: a company.
    Company,
    /// `H`: a Hindu Undivided Family (HUF).
    Huf,
    /// `F`: a firm or Limited Liability Partnership (LLP).
    Firm,
    /// `A`: an Association of Persons (AOP).
    AssociationOfPersons,
    /// `T`: a trust.
    Trust,
    /// `B`: a Body of Individuals (BOI).
    BodyOfIndividuals,
    /// `L`: a local authority.
    LocalAuthority,
    /// `J`: an artificial juridical person.
    ArtificialJuridical,
    /// `G`: a government agency.
    Government,
}

impl HolderType {
    /// Returns the holder type for a 4th-character code in PAN number, or `None` if the
    /// code is not one of `P C H F A T B L J G`.
    ///
    /// Codes are uppercase only: `b'p'` gives `None`.
    ///
    /// ```
    /// use bharat::HolderType;
    ///
    /// assert!(matches!(HolderType::from_code(b'C'), Some(HolderType::Company)));
    /// assert!(HolderType::from_code(b'X').is_none());
    /// ```
    pub const fn from_code(ch: u8) -> Option<Self> {
        match ch {
            b'P' => Some(HolderType::Individual),
            b'C' => Some(HolderType::Company),
            b'H' => Some(HolderType::Huf),
            b'F' => Some(HolderType::Firm),
            b'A' => Some(HolderType::AssociationOfPersons),
            b'T' => Some(HolderType::Trust),
            b'B' => Some(HolderType::BodyOfIndividuals),
            b'L' => Some(HolderType::LocalAuthority),
            b'J' => Some(HolderType::ArtificialJuridical),
            b'G' => Some(HolderType::Government),
            _ => None,
        }
    }

    /// Returns the 4th-character code in PAN Number for this holder type, e.g. `'P'` for
    /// [`HolderType::Individual`]. The reverse of [`HolderType::from_code`].
    ///
    /// ```
    /// use bharat::HolderType;
    ///
    /// assert_eq!(HolderType::Company.code(), 'C');
    /// ```
    pub const fn code(self) -> char {
        match self {
            HolderType::Individual => 'P',
            HolderType::Company => 'C',
            HolderType::Huf => 'H',
            HolderType::Firm => 'F',
            HolderType::AssociationOfPersons => 'A',
            HolderType::Trust => 'T',
            HolderType::BodyOfIndividuals => 'B',
            HolderType::LocalAuthority => 'L',
            HolderType::ArtificialJuridical => 'J',
            HolderType::Government => 'G',
        }
    }
}

/// A well-formed PAN (Permanent Account Number).
///
/// A PAN has 10 characters in the pattern `AAAAA9999A`: five letters, four
/// digits, one letter. The 4th letter is the [`HolderType`].
///
/// Holding a `Pan` means the input passed the format checks. It does **not**
/// mean the PAN was issued or is active: only the Income Tax Department can
/// confirm that. PAN has no public check digit, so only the format is checked.
#[derive(Debug, PartialEq, Eq)]
pub struct Pan([u8; 10]);

impl Pan {
    /// Parses a PAN in its exact form: 10 uppercase characters, no spaces.
    ///
    /// ```
    /// use bharat::{Error, Pan};
    ///
    /// assert!(Pan::parse("ABCPE1234F").is_ok());
    /// assert_eq!(Pan::parse("ABCXE1234F").err(), Some(Error::InvalidHolderType('X')));
    /// ```
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidLength`] if the input is not 10 bytes long.
    /// - [`Error::InvalidChar`] if a character is wrong for its position,
    ///   including lowercase letters, spaces and the number `0000`.
    /// - [`Error::InvalidHolderType`] if the 4th character is not a known
    ///   holder code.
    pub fn parse(s: &str) -> Result<Self, Error> {
        let b = s.as_bytes();

        if b.len() != 10 {
            return Err(Error::InvalidLength {
                expected: 10,
                found: b.len(),
            });
        }

        // Length is already checked, so this loops exactly 10 times.
        for (idx, byte) in b.iter().enumerate() {
            let ok = match idx {
                5..=8 => byte.is_ascii_digit(),
                _ => byte.is_ascii_uppercase(), // 0..=4 and 9
            };

            if !ok {
                // Every byte before `idx` passed, so it was ASCII: the byte
                // index equals the char index, and `nth` finds the bad char.
                let found = s.chars().nth(idx).unwrap_or(char::REPLACEMENT_CHARACTER);
                return Err(Error::InvalidChar { pos: idx, found });
            }
        }

        if HolderType::from_code(b[3]).is_none() {
            return Err(Error::InvalidHolderType(b[3] as char));
        }

        // Digits run from 0001 to 9999.
        if &b[5..9] == b"0000" {
            return Err(Error::InvalidChar { pos: 8, found: '0' });
        }

        Ok(Pan(b.try_into().unwrap()))
    }

    /// Returns the PAN as a string slice, e.g. `"ABCPE1234F"`.
    ///
    /// ```
    /// use bharat::Pan;
    ///
    /// let pan = Pan::parse("ABCPE1234F").unwrap();
    /// assert_eq!(pan.as_str(), "ABCPE1234F");
    /// ```
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.0).expect("Pan holds only ASCII")
    }

    /// Parses a PAN typed by a person: cleans the input first, then runs the
    /// same checks as [`Pan::parse`].
    ///
    /// Cleaning trims the ends, removes spaces and hyphens, and uppercases
    /// letters. It only fixes how the PAN is written: a wrong PAN still fails.
    ///
    /// ```
    /// use bharat::{Error, Pan};
    ///
    /// let pan = Pan::parse_lenient(" abcpe-1234 f ").unwrap();
    /// assert_eq!(pan.as_str(), "ABCPE1234F");
    ///
    /// assert_eq!(Pan::parse_lenient("abcxe1234f").err(), Some(Error::InvalidHolderType('X')));
    /// ```
    ///
    /// # Errors
    ///
    /// - [`Error::InvalidLength`] if the cleaned input is not 10 characters.
    /// - [`Error::InvalidChar`] if a character is non-ASCII or wrong for its
    ///   position. `pos` counts characters after cleaning.
    /// - [`Error::InvalidHolderType`] if the 4th character is not a known
    ///   holder code.
    pub fn parse_lenient(s: &str) -> Result<Self, Error> {
        let buff: [u8; 10] = normalize(s)?;
        let cleaned = core::str::from_utf8(&buff).expect("normalize outputs ASCII");
        Self::parse(cleaned)
    }

    /// Get the PAN Holder Type
    ///
    /// ```
    /// use bharat::{HolderType, Pan};
    ///
    /// let pan = Pan::parse("ABCPE1234F").unwrap();
    /// assert!(matches!(pan.holder_type(), HolderType::Individual));
    /// ```
    pub fn holder_type(&self) -> HolderType {
        HolderType::from_code(self.0[3]).unwrap()
    }

    /// Get the PAN Holder Name Initial
    ///
    /// ```
    /// use bharat::Pan;
    ///
    /// let pan = Pan::parse("ABCPE1234F").unwrap();
    /// assert_eq!(pan.name_initial(), 'E');
    /// ```
    pub fn name_initial(&self) -> char {
        self.0[4] as char
    }
}

/// Same as [`Pan::parse`] (strict), so `"ABCPE1234F".parse::<Pan>()` works.
impl FromStr for Pan {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        Self::parse(s)
    }
}

/// Same as [`Pan::parse`] (strict), so `Pan::try_from("ABCPE1234F")` works.
impl TryFrom<&str> for Pan {
    type Error = Error;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        Self::parse(s)
    }
}

/// Lets a `Pan` be looked up by a plain `&str`, e.g. `map.get("ABCPE1234F")`
/// on a `HashMap<Pan, _>`.
impl Borrow<str> for Pan {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

/// Prints the plain PAN, e.g. `ABCPE1234F`.
impl fmt::Display for Pan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `pad` (not `write_str`) so width and alignment work: `{:>12}`.
        f.pad(self.as_str())
    }
}

/// Lets a `Pan` be passed to functions that take `impl AsRef<str>`.
/// Same as [`Pan::as_str`].
impl AsRef<str> for Pan {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// Hashes a `Pan` exactly like its `&str` form.
///
/// Written by hand on purpose: a derived `Hash` would hash the bytes
/// differently from `str`, and lookups by `&str` would silently fail.
impl Hash for Pan {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.as_str().hash(h)
    }
}

#[cfg(test)]
mod tests {
    use super::{HolderType, Pan};
    use crate::Error;

    const CODES: [u8; 10] = *b"PCHFATBLJG";

    #[test]
    fn every_holder_type_round_trips() {
        for c in CODES {
            let holder = HolderType::from_code(c).unwrap();
            assert_eq!(holder.code(), c as char);
        }
    }

    #[test]
    fn unknown_code_is_none() {
        assert!(HolderType::from_code(b'X').is_none());
    }

    #[test]
    fn only_the_ten_codes_are_known() {
        for b in 0..=u8::MAX {
            assert_eq!(
                HolderType::from_code(b).is_some(),
                CODES.contains(&b),
                "byte {b}"
            );
        }
    }

    // `.err()` lets us compare errors without deriving anything on `Pan`.
    fn parse_err(s: &str) -> Option<Error> {
        Pan::parse(s).err()
    }

    #[test]
    fn valid_pan() {
        assert!(Pan::parse("ABCPE1234F").is_ok());
    }

    #[test]
    fn every_holder_type_parses() {
        for c in CODES {
            let s = [b'A', b'B', b'C', c, b'E', b'1', b'2', b'3', b'4', b'F'];
            let s = core::str::from_utf8(&s).unwrap();
            assert!(Pan::parse(s).is_ok(), "{s}");
        }
    }

    #[test]
    fn lowercase_is_rejected() {
        assert_eq!(
            parse_err("abcpe1234f"),
            Some(Error::InvalidChar { pos: 0, found: 'a' })
        );
    }

    #[test]
    fn unknown_holder_type() {
        assert_eq!(parse_err("ABCXE1234F"), Some(Error::InvalidHolderType('X')));
    }

    #[test]
    fn all_zero_number_is_rejected() {
        assert_eq!(
            parse_err("ABCPE0000F"),
            Some(Error::InvalidChar { pos: 8, found: '0' })
        );
        assert!(Pan::parse("ABCPE0001F").is_ok());
    }

    #[test]
    fn digit_where_letter_expected() {
        assert_eq!(
            parse_err("1BCPE1234F"),
            Some(Error::InvalidChar { pos: 0, found: '1' })
        );
        assert_eq!(
            parse_err("ABCPE12349"),
            Some(Error::InvalidChar { pos: 9, found: '9' })
        );
    }

    #[test]
    fn letter_where_digit_expected() {
        assert_eq!(
            parse_err("ABCPE1X34F"),
            Some(Error::InvalidChar { pos: 6, found: 'X' })
        );
    }

    #[test]
    fn wrong_length() {
        assert_eq!(
            parse_err("ABCPE1234"),
            Some(Error::InvalidLength {
                expected: 10,
                found: 9
            })
        );
        assert_eq!(
            parse_err(""),
            Some(Error::InvalidLength {
                expected: 10,
                found: 0
            })
        );
    }

    #[test]
    fn strict_parse_rejects_spaces() {
        assert_eq!(
            parse_err(" ABCPE1234"),
            Some(Error::InvalidChar { pos: 0, found: ' ' })
        );
    }

    #[test]
    fn non_ascii_is_an_error_not_a_panic() {
        // 10 bytes, so it passes the length check and fails on the char.
        assert_eq!(
            parse_err("ABCPE१2F"),
            Some(Error::InvalidChar {
                pos: 5, found: '१'
            })
        );
        // 10 characters but 11 bytes: rejected on length.
        assert_eq!(
            parse_err("ABCPEé234F"),
            Some(Error::InvalidLength {
                expected: 10,
                found: 11
            })
        );
    }

    #[test]
    fn lenient_accepts_lowercase() {
        assert!(Pan::parse_lenient("abcpe1234f").is_ok());
    }

    #[test]
    fn lenient_accepts_spaces_and_hyphens() {
        assert!(Pan::parse_lenient(" ABCPE 1234F ").is_ok());
        assert!(Pan::parse_lenient("ABCPE-1234-F").is_ok());
    }

    #[test]
    fn lenient_still_rejects_bad_holder_type() {
        assert_eq!(
            Pan::parse_lenient("abcxe1234f").err(),
            Some(Error::InvalidHolderType('X'))
        );
    }

    #[test]
    fn holder_type_is_individual() {
        let pan = Pan::parse("ABCPE1234F").unwrap();
        assert!(matches!(pan.holder_type(), HolderType::Individual));
    }

    #[test]
    fn name_initial_is_fifth_char() {
        let pan = Pan::parse("ABCPE1234F").unwrap();
        assert_eq!(pan.name_initial(), 'E');
    }

    #[test]
    fn from_str_works() {
        assert!("ABCPE1234F".parse::<Pan>().is_ok());
        assert_eq!(
            "abcpe1234f".parse::<Pan>().err(),
            Some(Error::InvalidChar { pos: 0, found: 'a' })
        );
    }

    // Fails if `Hash` is ever derived: a derived hash of `[u8; 10]` differs
    // from the hash of `str`, so `get` by `&str` would return `None`.
    #[test]
    fn hashmap_lookup_by_str() {
        let mut map = std::collections::HashMap::new();
        map.insert(Pan::parse("ABCPE1234F").unwrap(), 1);

        assert_eq!(map.get("ABCPE1234F"), Some(&1));
        assert_eq!(map.get("ABCPE1234G"), None);
    }
}
