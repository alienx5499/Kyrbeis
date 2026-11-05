//! Pure codec for the single `receipts` column.
//!
//! Layout: big-endian `u32` count, then per receipt a `u32` URL length and the
//! URL bytes, then a `u32` data length and the data bytes.
use super::error::AnchorError;
use kyrbeis_ots::proof::Receipt;

/// Encode receipts. Panics only if a field exceeds `u32::MAX` bytes, which the
/// calendar size limits rule out.
pub fn encode_receipts(receipts: &[Receipt]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&len32(receipts.len()));
    for r in receipts {
        out.extend_from_slice(&len32(r.calendar.len()));
        out.extend_from_slice(r.calendar.as_bytes());
        out.extend_from_slice(&len32(r.bytes.len()));
        out.extend_from_slice(&r.bytes);
    }
    out
}

/// Decode receipts; truncation, trailing bytes and non-UTF-8 URLs are
/// `AnchorError::BadReceipts`.
pub fn decode_receipts(bytes: &[u8]) -> Result<Vec<Receipt>, AnchorError> {
    let mut rest = bytes;
    let count = take_len(&mut rest)?;
    // Each receipt needs at least 8 bytes, so a huge count cannot over-allocate.
    let mut out = Vec::with_capacity(count.min(rest.len() / 8));
    for _ in 0..count {
        let url = take_block(&mut rest)?;
        let calendar = String::from_utf8(url.to_vec()).map_err(|_| AnchorError::BadReceipts)?;
        let data = take_block(&mut rest)?;
        out.push(Receipt {
            calendar,
            bytes: data.to_vec(),
        });
    }
    if rest.is_empty() {
        Ok(out)
    } else {
        Err(AnchorError::BadReceipts)
    }
}

fn len32(n: usize) -> [u8; 4] {
    u32::try_from(n).expect("field fits in u32").to_be_bytes()
}

fn take_len(rest: &mut &[u8]) -> Result<usize, AnchorError> {
    let (head, tail) = rest
        .split_first_chunk::<4>()
        .ok_or(AnchorError::BadReceipts)?;
    *rest = tail;
    usize::try_from(u32::from_be_bytes(*head)).map_err(|_| AnchorError::BadReceipts)
}

fn take_block<'a>(rest: &mut &'a [u8]) -> Result<&'a [u8], AnchorError> {
    let n = take_len(rest)?;
    if rest.len() < n {
        return Err(AnchorError::BadReceipts);
    }
    let (block, tail) = rest.split_at(n);
    *rest = tail;
    Ok(block)
}
