//! The single rounding function used for tax amounts.

/// Divide and round half up (ties toward +infinity). `den` must be positive.
pub fn div_round_half_up(num: i128, den: i128) -> i128 {
    debug_assert!(den > 0, "denominator must be positive");
    (2 * num + den).div_euclid(2 * den)
}
