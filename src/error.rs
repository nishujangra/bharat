//! This error is shared by every identifie

use core::fmt;

/// Why input is not well-formed indentifier
///
/// New variants can be added in future minor releas, so match on this enum
#[derive(Debug)]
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
}


impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidLength {expected, found} => {
                write!(f, "expected {expected} characters, but found {found}")
            }
            Error::InvalidChar {pos, found} => {
                write!(f, "invalid character {found:?} at position {pos}")
            }
            Error::InvalidHolderType(c) => write!(f, "unknown PAN holder type {c:?}"),
        }
    }
}

impl core::error::Error for Error {}
