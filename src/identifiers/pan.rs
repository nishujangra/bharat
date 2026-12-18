use crate::Error;

#[non_exhaustive]
pub enum HolderType {
    Individual,            // P
    Company,               // C
    Huf,                   // H
    Firm,                  // F  (also LLP)
    AssociationOfPersons,  // A
    Trust,                 // T
    BodyOfIndividuals,     // B
    LocalAuthority,        // L
    ArtificialJuridical,   // J
    Government,            // G
}

impl HolderType {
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



