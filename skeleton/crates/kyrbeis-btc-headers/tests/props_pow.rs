//! Example tests for the nBits target algorithm. proves HDR-3.3, HDR-3.4

use kyrbeis_btc_headers::error::HeaderError;
use kyrbeis_btc_headers::pow::target;

fn expect(prefix: &[(usize, u8)]) -> [u8; 32] {
    let mut t = [0u8; 32];
    for (i, b) in prefix {
        t[*i] = *b;
    }
    t
}

#[test]
fn genesis_bits_0x1d00ffff() {
    // proves HDR-3.3
    assert_eq!(target(0x1d00_ffff), Ok(expect(&[(4, 0xff), (5, 0xff)])));
}

#[test]
fn regtest_bits_0x207fffff() {
    // proves HDR-3.3
    assert_eq!(
        target(0x207f_ffff),
        Ok(expect(&[(0, 0x7f), (1, 0xff), (2, 0xff)]))
    );
}

#[test]
fn small_exponent_shifts_mantissa_right() {
    // proves HDR-3.3
    assert_eq!(target(0x0300_0001), Ok(expect(&[(31, 0x01)])));
    assert_eq!(target(0x0200_0100), Ok(expect(&[(31, 0x01)])));
    assert_eq!(target(0x0112_3456), Ok(expect(&[(31, 0x12)])));
}

#[test]
fn small_exponent_shifted_to_zero_is_bad_pow() {
    // proves HDR-3.4
    assert_eq!(target(0x0100_3456), Err(HeaderError::BadPow));
    assert_eq!(target(0x0000_0001), Err(HeaderError::BadPow));
}

#[test]
fn zero_mantissa_is_bad_pow() {
    // proves HDR-3.4
    assert_eq!(target(0x1d00_0000), Err(HeaderError::BadPow));
    assert_eq!(target(0x0000_0000), Err(HeaderError::BadPow));
}

#[test]
fn negative_is_bad_pow() {
    // proves HDR-3.4
    assert_eq!(target(0x1d80_ffff), Err(HeaderError::BadPow));
    assert_eq!(target(0x0480_0001), Err(HeaderError::BadPow));
}

#[test]
fn overflow_is_bad_pow() {
    // proves HDR-3.4
    assert_eq!(target(0x2300_0001), Err(HeaderError::BadPow)); // exp 35
    assert_eq!(target(0x2200_0100), Err(HeaderError::BadPow)); // exp 34, byte in prefix
    assert_eq!(target(0x2400_0001), Err(HeaderError::BadPow)); // exp 36
    assert_eq!(target(0xff7f_ffff), Err(HeaderError::BadPow));
}

#[test]
fn largest_fitting_exponent_is_accepted() {
    // proves HDR-3.3
    assert_eq!(target(0x2200_00ff), Ok(expect(&[(0, 0xff)])));
    assert_eq!(target(0x2100_ffff), Ok(expect(&[(0, 0xff), (1, 0xff)])));
}
