//! Normalize the input, every ID type will use this

use crate::Error;

/// Drop ' ', '-' and give uppercase ASCII, copy to fixed buffer
/// for eg 'ab-c d' ----> "ABCD"
#[allow(dead_code)] // for now
pub(crate) fn normalize<const N: usize>(s: &str) -> Result<[u8; N], Error> {
    let mut buff = [0u8; N];
    let mut len = 0;

    for ch in s.trim().chars() {
        if ch == ' ' || ch == '-' {
            continue;
        }
        if !ch.is_ascii() {
            return Err(Error::InvalidChar {
                pos: len,
                found: ch,
            });
        }
        if len < N {
            buff[len] = ch.to_ascii_uppercase() as u8;
        }

        len += 1;
    }

    if len != N {
        return Err(Error::InvalidLength {
            expected: N,
            found: len,
        });
    }

    Ok(buff)
}

#[cfg(test)]
mod tests {
    use super::normalize;
    use crate::Error;

    #[test]
    fn strips_spaces_hyphens_and_uppercases() {
        assert_eq!(normalize::<4>(" ab-c d "), Ok(*b"ABCD"));
    }

    #[test]
    fn exact_input_is_unchanged() {
        assert_eq!(normalize::<10>("ABCPE1234F"), Ok(*b"ABCPE1234F"));
    }

    #[test]
    fn digits_pass_through() {
        assert_eq!(normalize::<12>("2345 6789 0124"), Ok(*b"234567890124"));
    }

    #[test]
    fn too_short() {
        assert_eq!(
            normalize::<4>("ab c"),
            Err(Error::InvalidLength {
                expected: 4,
                found: 3
            })
        );
    }

    #[test]
    fn too_long_reports_real_length() {
        assert_eq!(
            normalize::<4>("abcdefg"),
            Err(Error::InvalidLength {
                expected: 4,
                found: 7
            })
        );
    }

    #[test]
    fn empty_and_only_separators() {
        let err = Err(Error::InvalidLength {
            expected: 4,
            found: 0,
        });
        assert_eq!(normalize::<4>(""), err);
        assert_eq!(normalize::<4>(" - - "), err);
    }

    #[test]
    fn non_ascii_is_an_error_not_a_panic() {
        assert_eq!(
            normalize::<4>("२"),
            Err(Error::InvalidChar {
                pos: 0, found: '२'
            })
        );
    }

    #[test]
    fn non_ascii_pos_counts_after_cleanup() {
        // 'é' is the 4th character typed, but position 2 once "-" is dropped.
        assert_eq!(
            normalize::<4>("ab-é"),
            Err(Error::InvalidChar {
                pos: 2, found: 'é'
            })
        );
    }

    #[test]
    fn other_ascii_is_copied_for_parse_to_reject() {
        assert_eq!(normalize::<4>("ab\tc"), Ok(*b"AB\tC"));
    }
}
