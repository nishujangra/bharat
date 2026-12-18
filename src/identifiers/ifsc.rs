use core::{fmt, str::FromStr};

use crate::{Error, normalize::normalize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ifsc([u8; 11]);

impl Ifsc {
    pub fn parse(s: &str) -> Result<Self, Error> {
        let b = s.as_bytes();
        if b.len() != 11 { 
            return Err(Error::InvalidLength { expected: 11, found: b.len() }); 
        }

        for (idx, byte) in b.iter().enumerate() {
            let ok = match idx {
                0..=3  => byte.is_ascii_uppercase(),
                4      => *byte == b'0',
                _ => byte.is_ascii_uppercase() || byte.is_ascii_digit(), // as rest are 5..=10
            };

            if !ok {
                // Every byte before `idx` passed, so it was ASCII: the byte
                // index equals the char index, and `nth` finds the bad char.
                let found = s.chars().nth(idx).unwrap_or(char::REPLACEMENT_CHARACTER);
                return Err(Error::InvalidChar { pos: idx, found });
            }
        }
        Ok(Ifsc(b.try_into().unwrap()))
    }

    pub fn parse_lenient(s: &str) -> Result<Self, Error> {
        let buff: [u8; 11] = normalize(s)?;
        let cleaned = core::str::from_utf8(&buff).expect("normalize outputs ASCII");
        Self::parse(cleaned)
    }
    
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.0).expect("IFSC holds only ASCII")
    }

    pub fn bank_code(&self) -> &str   { 
        &self.as_str()[0..4] 
    }
    
    
    pub fn branch_code(&self) -> &str { 
        &self.as_str()[5..11] 
    }
}



impl FromStr for Ifsc {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Error> {
        Self::parse(s)
    }
}



impl TryFrom<&str> for Ifsc {
    type Error = Error;

    fn try_from(s: &str) -> Result<Self, Error> {
        Self::parse(s)
    }
}



/// Prints the plain IFSC, e.g. `ABCD0123456`.
impl fmt::Display for Ifsc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `pad` (not `write_str`) so width and alignment work: `{:>14}`.
        f.pad(self.as_str())
    }
}

impl AsRef<str> for Ifsc {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}