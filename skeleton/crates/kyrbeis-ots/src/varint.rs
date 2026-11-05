//! Little-endian base-128 variable-length unsigned integers, as OTS uses.
use crate::error::OtsError;

/// Append `value` to `out` in base-128 form.
pub fn write_varuint(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let low = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(low);
            return;
        }
        out.push(low | 0x80);
    }
}

/// Read one integer from `bytes` at `*pos`, advancing `*pos` past it.
///
/// Ends early input as `Truncated`; more than ten bytes, or a value that does
/// not fit in 64 bits, is `BadVarint`.
pub fn read_varuint(bytes: &[u8], pos: &mut usize) -> Result<u64, OtsError> {
    let mut value: u64 = 0;
    for i in 0..10 {
        let byte = *bytes.get(*pos).ok_or(OtsError::Truncated)?;
        *pos += 1;
        let chunk = u64::from(byte & 0x7f);
        if i == 9 && chunk > 1 {
            return Err(OtsError::BadVarint);
        }
        value |= chunk << (7 * i);
        if byte & 0x80 == 0 {
            return Ok(value);
        }
    }
    Err(OtsError::BadVarint)
}
