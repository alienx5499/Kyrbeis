//! Age against the Window: when a digest has waited too long for an anchor.
use kyrbeis_anchoring::domain::time::parse_utc;

/// The moment a digest counts as issued: the earlier of the stored and the
/// mirror's `issued_at`. `issued_at` is not covered by the digest root, so the
/// earlier time wins. `None` means a time could not be read, which counts as
/// old.
pub fn effective_issued(stored: &str, mirror: Option<&str>) -> Option<u64> {
    let stored = parse_utc(stored).ok()?;
    match mirror {
        None => Some(stored),
        Some(m) => Some(stored.min(parse_utc(m).ok()?)),
    }
}

/// True when the age is above the Window. An age equal to the Window is not
/// old. An unreadable issue time is old.
pub fn is_old(now_secs: u64, issued: Option<u64>, window_secs: u64) -> bool {
    match issued {
        None => true,
        Some(i) => now_secs.saturating_sub(i) > window_secs,
    }
}
