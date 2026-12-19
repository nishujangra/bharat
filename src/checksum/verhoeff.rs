//! Verhoeff check digit, used by Aadhaar.
//!

/// Multiplication table (`d`): combines two digits.
#[allow(dead_code)]
const D: [[u8; 10]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 2, 3, 4, 0, 6, 7, 8, 9, 5],
    [2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
    [3, 4, 0, 1, 2, 8, 9, 5, 6, 7],
    [4, 0, 1, 2, 3, 9, 5, 6, 7, 8],
    [5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
    [6, 5, 9, 8, 7, 1, 0, 4, 3, 2],
    [7, 6, 5, 9, 8, 2, 1, 0, 4, 3],
    [8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
    [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
];

/// Permutation table (`p`): shuffles a digit by its position. Repeats every 8.
#[allow(dead_code)]
const P: [[u8; 10]; 8] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
    [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
    [8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
    [9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
    [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
    [2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
    [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
];

/// Inverse table (`inv`): turns the final value into the check digit.
#[allow(dead_code)]
const INV: [u8; 10] = [0, 4, 3, 2, 1, 5, 6, 7, 8, 9];

/// Returns `true` if the last digit is the correct Verhoeff check digit for
/// the digits before it.
///
/// `digits` must hold digit **values** `0..=9`, not ASCII characters: convert
/// with `b - b'0'` first. Any value above 9 panics on an out-of-bounds index.
///
/// For example, `[2, 3, 6, 3]` is valid and `[2, 3, 6, 4]` is not.
#[allow(dead_code)]
pub(crate) fn is_valid(digits: &[u8]) -> bool {
    let mut c = 0;
    for (i, &d) in digits.iter().rev().enumerate() {
        c = D[c as usize][P[i % 8][d as usize] as usize]; // verhoeff check and d as usize because d was u8
    }

    c == 0
}

/// Returns the Verhoeff check digit to append to `digits`.
///
/// `digits` is the number **without** its check digit. Positions are shifted
/// by one (`i + 1`) because the check digit will take position 0 once appended.
///
/// `digits` must hold digit **values** `0..=9`, not ASCII characters: convert
/// with `b - b'0'` first. Any value above 9 panics on an out-of-bounds index.
///
/// For example, `[2, 3, 6]` gives `3`, so `2363` is valid.
#[allow(dead_code)]
pub(crate) fn check_digit(digits: &[u8]) -> u8 {
    let mut c = 0;
    for (i, &d) in digits.iter().rev().enumerate() {
        c = D[c as usize][P[(i + 1) % 8][d as usize] as usize];
    }
    INV[c as usize]
}

#[cfg(test)]
mod tests {
    use super::{check_digit, is_valid};

    /// Turns `"2363"` into `[2, 3, 6, 3]`.
    fn digits<const N: usize>(s: &str) -> [u8; N] {
        let mut out = [0; N];
        for (o, b) in out.iter_mut().zip(s.bytes()) {
            *o = b - b'0';
        }
        out
    }

    /// Deterministic 11-digit inputs, each with its check digit appended.
    fn valid_numbers() -> impl Iterator<Item = [u8; 12]> {
        let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
        (0..1000).map(move |_| {
            let mut n = [0; 12];
            for d in n.iter_mut().take(11) {
                // xorshift: cheap, no dependency
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                *d = (seed % 10) as u8;
            }
            n[11] = check_digit(&n[..11]);
            n
        })
    }

    #[test]
    fn worked_example() {
        assert_eq!(check_digit(&[2, 3, 6]), 3);
        assert!(is_valid(&[2, 3, 6, 3]));
        assert!(!is_valid(&[2, 3, 6, 4]));
    }

    #[test]
    fn fake_aadhaar_check_digit() {
        assert_eq!(check_digit(&digits::<11>("23456789012")), 4);
        assert!(is_valid(&digits::<12>("234567890124")));
    }

    #[test]
    fn round_trip() {
        for n in valid_numbers() {
            assert!(is_valid(&n), "{n:?}");
        }
    }

    #[test]
    fn every_single_digit_change_fails() {
        for n in valid_numbers() {
            for pos in 0..n.len() {
                for d in 0..10 {
                    if d == n[pos] {
                        continue;
                    }
                    let mut bad = n;
                    bad[pos] = d;
                    assert!(!is_valid(&bad), "{n:?} with {d} at {pos}");
                }
            }
        }
    }

    #[test]
    fn every_adjacent_swap_fails() {
        for n in valid_numbers() {
            for pos in 0..n.len() - 1 {
                if n[pos] == n[pos + 1] {
                    continue;
                }
                let mut bad = n;
                bad.swap(pos, pos + 1);
                assert!(!is_valid(&bad), "{n:?} swapped at {pos}");
            }
        }
    }

    #[test]
    fn adjacent_swap_regression() {
        // A wrong `P` table once let both of these pass.
        assert!(is_valid(&digits::<12>("500080636082")) != is_valid(&digits::<12>("500080366082")));
    }
}
