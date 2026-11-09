//! When a loop is due (LOOP-1.1, LOOP-2.1). Pure.

/// True when the loop never ran, or `interval` seconds passed since `last`.
/// A clock that went back is not due.
pub fn due(last: Option<u64>, now: u64, interval: u64) -> bool {
    last.is_none_or(|l| now.saturating_sub(l) >= interval)
}
