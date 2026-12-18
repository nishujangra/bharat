//! Parse an IFSC from the command line and print its parts.
//!
//! ```sh
//! cargo run --example ifsc -- "abcd-0123456"
//! ```

use std::{env, process::ExitCode};

use bharat::Ifsc;

fn main() -> ExitCode {
    let Some(input) = env::args().nth(1) else {
        eprintln!("usage: cargo run --example ifsc -- <IFSC>");
        return ExitCode::FAILURE;
    };

    let ifsc = match Ifsc::parse_lenient(&input) {
        Ok(ifsc) => ifsc,
        Err(e) => {
            eprintln!("invalid IFSC {input:?}: {e}");
            return ExitCode::FAILURE;
        }
    };

    println!("IFSC:        {ifsc}");
    println!("bank code:   {}", ifsc.bank_code());
    println!("branch code: {}", ifsc.branch_code());
    ExitCode::SUCCESS
}
