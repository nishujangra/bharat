//! This error is shared by every identifie

use core::fmt;

/// Why input is not well-formed indentifier
///
/// New variants can be added in future minor releas, so match on this enum
#[derive(Debug, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// Wrong Length of the input
    InvalidLength {
        /// Length the identifier must have
        expected: usize,
        /// Length of the input
        found: usize,
    },

    /// Character not allowed at this positiong
    InvalidChar {
        /// 0-based indexing
        pos: usize,
        /// found character
        found: char,
    },

    /// 4th Character of PAN is not holder type (not in P, C, H, F, A, T, B, L, J, G)
    InvalidHolderType(char),

    /// Check digit does not match the rest of the identifier (Aadhaar)
    InvalidChecksum,

    /// Aadhaar starts with 0 or 1, which is never issued
    InvalidLeadingDigit,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidLength { expected, found } => {
                write!(f, "expected {expected} characters, but found {found}")
            }
            Error::InvalidChar { pos, found } => {
                write!(f, "invalid character {found:?} at position {pos}")
            }
            Error::InvalidHolderType(c) => write!(f, "unknown PAN holder type {c:?}"),
            Error::InvalidChecksum => write!(f, "check digit does not match"),
            Error::InvalidLeadingDigit => write!(f, "Aadhaar cannot start with 0 or 1"),
        }
    }
}

impl core::error::Error for Error {}

// TESTS
#[cfg(test)]
mod tests {
    use super::Error;
    use std::string::ToString;

    #[test]
    fn display_invalid_length() {
        let e = Error::InvalidLength {
            expected: 10,
            found: 9,
        };
        assert_eq!(e.to_string(), "expected 10 characters, but found 9");
    }

    #[test]
    fn display_invalid_char() {
        let e = Error::InvalidChar { pos: 3, found: 'x' };
        assert_eq!(e.to_string(), "invalid character 'x' at position 3");
    }

    #[test]
    fn display_invalid_holder_type() {
        let e = Error::InvalidHolderType('X');
        assert_eq!(e.to_string(), "unknown PAN holder type 'X'");
    }

    #[test]
    fn display_invalid_checksum() {
        let e = Error::InvalidChecksum;
        assert_eq!(e.to_string(), "check digit does not match");
    }

    #[test]
    fn display_invalid_leading_digit() {
        let e = Error::InvalidLeadingDigit;
        assert_eq!(e.to_string(), "Aadhaar cannot start with 0 or 1");
    }

    #[test]
    fn implements_std_error() {
        fn assert_error<E: core::error::Error>() {}
        assert_error::<Error>();
    }
}
