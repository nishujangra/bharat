//! Parse an Aadhaar number from the command line and print it masked.
//!
//! ```sh
//! cargo run --example aadhaar -- "2345 6789 0124"
//! ```

use std::{env, process::ExitCode};

use bharat::Aadhaar;

fn main() -> ExitCode {
    let Some(input) = env::args().nth(1) else {
        eprintln!("usage: cargo run --example aadhaar -- <AADHAAR>");
        return ExitCode::FAILURE;
    };

    let aadhaar = match Aadhaar::parse_lenient(&input) {
        Ok(aadhaar) => aadhaar,
        Err(e) => {
            // Don't echo the input: it may be a real Aadhaar number.
            eprintln!("invalid Aadhaar: {e}");
            return ExitCode::FAILURE;
        }
    };

    println!("Aadhaar: {aadhaar}");
    println!("last 4:  {}", aadhaar.last4());
    ExitCode::SUCCESS
}
