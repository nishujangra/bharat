//! # bharat
//!
//! Offline validation and formatting for Indian identifiers and numbers.
//!
//! Validation here means **well-formed**: correct length, characters and
//! check digit. It does not prove an ID was issued or is active.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

// Tests always need std (the test harness and `to_string`), even with
// `--no-default-features`.
#[cfg(any(feature = "std", test))]
extern crate std;

mod error;
mod identifiers;
mod normalize;

pub use error::Error;
pub use identifiers::pan::{HolderType, Pan};
pub use identifiers::ifsc::Ifsc;
