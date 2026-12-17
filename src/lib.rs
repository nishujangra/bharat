//! # bharat
//!
//! Offline validation and formatting for Indian identifiers and numbers.
//!
//! Validation here means **well-formed**: correct length, characters and
//! check digit. It does not prove an ID was issued or is active.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(feature = "std")]
extern crate std;
