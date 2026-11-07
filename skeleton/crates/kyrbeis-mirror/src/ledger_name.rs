//! Ledger name check: a ledger name must be one safe path component.

use crate::error::MirrorError;
use kyrbeis_ledger::domain::journal::LedgerId;

const MAX_BYTES: usize = 128;
const FILE_SUFFIX: &str = ".jsonl";

/// Accepts 1 to 128 bytes with no `/`, `\`, NUL or control character, and not `.` or `..`.
pub fn check(l: &LedgerId) -> Result<&str, MirrorError> {
    let s = l.as_str();
    let bad = s.is_empty()
        || s.len() > MAX_BYTES
        || s == "."
        || s == ".."
        || s.chars().any(|c| c == '/' || c == '\\' || c.is_control());
    if bad {
        Err(MirrorError::BadLedgerName)
    } else {
        Ok(s)
    }
}

/// `check`, and also rejects a `.jsonl` suffix: ledger `a` owns file `a.jsonl`,
/// so a ledger named `a.jsonl` would collide with it. For Dir and Git mirrors.
pub fn check_file_ledger(l: &LedgerId) -> Result<&str, MirrorError> {
    let s = check(l)?;
    if s.ends_with(FILE_SUFFIX) {
        Err(MirrorError::BadLedgerName)
    } else {
        Ok(s)
    }
}
