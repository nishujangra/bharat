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
    for(i, &d) in digits.iter().rev().enumerate() {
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