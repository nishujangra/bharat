//! # bharat
//!
//! Offline validation for Indian identifiers. Zero dependencies, `no_std`,
//! no heap allocation.
//!
//! | Type     | Identifier                          | Checks                          |
//! |----------|-------------------------------------|---------------------------------|
//! | [`Pan`]  | Permanent Account Number            | Format, holder type             |
//! | [`Ifsc`] | Indian Financial System Code        | Format, bank and branch code    |
//! | [`Aadhaar`] | Aadhaar number (UIDAI)           | Format, Verhoeff check digit; prints masked |
//!
//! ## Quick example
//!
//! ```
//! use bharat::{HolderType, Ifsc, Pan};
//!
//! # fn main() -> Result<(), bharat::Error> {
//! // `parse_lenient` accepts what people type: lowercase, spaces, hyphens.
//! let pan = Pan::parse_lenient("abcpe 1234f")?;
//! assert_eq!(pan.as_str(), "ABCPE1234F");
//! assert!(matches!(pan.holder_type(), HolderType::Individual));
//!
//! // `parse` is strict: the exact format only.
//! let ifsc = Ifsc::parse("ABCD0123456")?;
//! assert_eq!(ifsc.bank_code(), "ABCD");
//!
//! // Errors say what is wrong and where.
//! assert!(Pan::parse("ABCXE1234F").is_err());
//! # Ok(())
//! # }
//! ```
//!
//! ## Well-formed, not verified
//!
//! Every check runs offline, and nothing is sent anywhere. A parsed value is
//! **well-formed**: the right length, the right character in each position and,
//! where the ID has one, a matching check digit. That catches typos.
//!
//! Aadhaar's Verhoeff check digit is verified. PAN and IFSC have no public
//! check digit, so for them only the format is checked.
//!
//! It does **not** prove the ID was issued, is still active, or belongs to a
//! particular person or business. Only the issuing authority can confirm that.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

// Tests always need std (the test harness and `to_string`), even with
// `--no-default-features`.
#[cfg(any(feature = "std", test))]
extern crate std;

mod checksum;
mod error;
mod identifiers;
mod normalize;

pub use error::Error;
pub use identifiers::aadhaar::Aadhaar;
pub use identifiers::ifsc::Ifsc;
pub use identifiers::pan::{HolderType, Pan};
