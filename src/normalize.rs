//! Normalize the input, every ID type will use this

use crate::Error;



/// Drop ' ', '-' and give uppercase ASCII, copy to fixed buffer
/// for eg 'ab-c d' ----> "ABCD"
pub(crate) fn normalize<const N: usize>(s: &str) -> Result<[u8; N], Error> {
    let mut buff = [0u8; N];
    let mut len = 0;

    for ch in s.trim().chars() {
        if ch == ' ' || ch == '-' {
            continue;
        }
        if !ch.is_ascii() {
            return Err(Error::InvalidChar { pos: len, found: ch });
        }
        if len < N {
            buff[len] = ch.to_ascii_uppercase() as u8;
        }

        len += 1;
    }

    if len != N {
        return Err(Error::InvalidLength { expected: N, found: len });
    }

    Ok(buff)
}