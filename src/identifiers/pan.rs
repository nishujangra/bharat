use crate::Error;


/// This is enum for the HolderType value in PAN Card Number
///
/// The 4th character of a PAN says what kind of holder it belongs to.
/// For example, in `ABCPE1234F` the 4th character is `P`, an individual.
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
            _ => None
        }
    }

    /// Returns the 4th-character code in PAN Number for this holder type, e.g. `'P'` for
    /// [`HolderType::Individual`]. The reverse of [`HolderType::from_code`].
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





pub struct Pan([u8;10]);


impl Pan {
    pub fn parse(s: &str) -> Result<Self, Error> {
        let b = s.as_bytes();

        if b.len() != 10 {
            return Err(Error::InvalidLength { expected: 10, found: b.len() });
        }

        for idx in 0..10 {
            let ok = match idx {
                5..=8 => b[idx].is_ascii_digit(),
                _ => b[idx].is_ascii_uppercase(), // 0..=4 and 9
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
}




#[cfg(test)]
mod tests {
    use super::HolderType;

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
            assert_eq!(HolderType::from_code(b).is_some(), CODES.contains(&b), "byte {b}");
        }
    }
}
