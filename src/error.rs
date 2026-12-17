//! This error is shared by every identifie

/// Why input is not well-formed indentifier
///
/// New variants can be added in future minor releas, so match on this enum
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
        post: usize,
        /// found character
        found: char,
    },

    /// 4th Character of PAN is not holder type (not in P, C, H, F, A, T, B, L, J, G)
    InvalidHolderType(char),
}
