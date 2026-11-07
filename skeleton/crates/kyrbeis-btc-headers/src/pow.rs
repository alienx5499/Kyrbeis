//! Compact target (nBits) decoding into a 32-byte big-endian target. Pure part.
//!
//! A 35-byte buffer turns every shift into an index, so no big-integer type
//! and no overflow arithmetic are needed (HDR-3.3, HDR-3.4).

use crate::error::HeaderError;

/// Decode `bits` into a 256-bit big-endian target, or `BadPow` when the
/// encoding is negative, zero or overflows 256 bits.
pub fn target(bits: u32) -> Result<[u8; 32], HeaderError> {
    let exp = (bits >> 24) as usize;
    let mant = bits & 0x007f_ffff;
    let neg = bits & 0x0080_0000 != 0;

    if mant == 0 || neg {
        return Err(HeaderError::BadPow);
    }

    let mut buf = [0u8; 35];
    if exp <= 3 {
        let v = mant >> (8 * (3 - exp));
        if v == 0 {
            return Err(HeaderError::BadPow);
        }
        buf[31..35].copy_from_slice(&v.to_be_bytes());
    } else if exp > 35 {
        return Err(HeaderError::BadPow);
    } else {
        let m = mant.to_be_bytes();
        buf[35 - exp..38 - exp].copy_from_slice(&m[1..4]);
    }

    if buf[0..3].iter().any(|b| *b != 0) {
        return Err(HeaderError::BadPow);
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&buf[3..35]);
    Ok(out)
}
