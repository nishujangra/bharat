//! Parse a PAN from the command line and print its parts.
//!
//! ```sh
//! cargo run --example pan -- "abcpe 1234f"
//! ```

use std::{env, process::ExitCode};

use bharat::{HolderType, Pan};

fn main() -> ExitCode {
    let Some(input) = env::args().nth(1) else {
        eprintln!("usage: cargo run --example pan -- <PAN>");
        return ExitCode::FAILURE;
    };

    let pan = match Pan::parse_lenient(&input) {
        Ok(pan) => pan,
        Err(e) => {
            eprintln!("invalid PAN {input:?}: {e}");
            return ExitCode::FAILURE;
        }
    };

    let holder = pan.holder_type();
    // Look up the name first: `code()` takes `holder` by value and uses it up.
    let name = holder_name(&holder);
    println!("PAN:          {pan}");
    println!("holder type:  {} ({name})", holder.code());
    println!("name initial: {}", pan.name_initial());
    ExitCode::SUCCESS
}

fn holder_name(holder: &HolderType) -> &'static str {
    match holder {
        HolderType::Individual => "individual",
        HolderType::Company => "company",
        HolderType::Huf => "Hindu Undivided Family",
        HolderType::Firm => "firm / LLP",
        HolderType::AssociationOfPersons => "association of persons",
        HolderType::Trust => "trust",
        HolderType::BodyOfIndividuals => "body of individuals",
        HolderType::LocalAuthority => "local authority",
        HolderType::ArtificialJuridical => "artificial juridical person",
        HolderType::Government => "government agency",
        // `HolderType` is `#[non_exhaustive]`: new codes may be added later.
        _ => "other",
    }
}
