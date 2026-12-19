use crate::{Error, checksum::verhoeff};



#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Aadhaar([u8; 12]);

impl Aadhaar {
    pub fn parse(s: &str) -> Result<Self, Error> {
        let b = s.as_bytes();

        if b.len() !=  12 {
            return Err(Error::InvalidLength { expected: 12, found: b.len() });
        }

        for (idx, &byte) in b.iter().enumerate() {
            if !byte.is_ascii_digit() {
                return Err(Error::InvalidChar { pos: idx, found: s.chars().nth(idx).unwrap_or(char::REPLACEMENT_CHARACTER) })
            }
        }

        if b[0] == b'0' || b[0] == b'1' {
            return Err(Error::InvalidLeadingDigit);
        }

        let adh: [u8; 12] = b.try_into().unwrap(); // length was checked above
        let digits = adh.map(|x| x - b'0');

        if !verhoeff::is_valid(&digits) {
            return Err(Error::InvalidChecksum);
        }

        Ok(Aadhaar(adh))
    }
}