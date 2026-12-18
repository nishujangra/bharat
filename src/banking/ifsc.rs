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
                4      => byte == b'0',
                5..=10 => byte.is_ascii_uppercase() || b[pos].is_ascii_digit(),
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

    }

    pub fn bank_code(&self) -> &str   { 
        &self.as_str()[0..4] 
    }
    
    
    pub fn branch_code(&self) -> &str { 
        &self.as_str()[5..11] 
    }
}
