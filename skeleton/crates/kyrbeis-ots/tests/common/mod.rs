//! Shared helpers for fixture-dependent tests (ANC-15).
//!
//! Fixture files live in `tests/fixtures/`. Every constant below is `None`
//! until the user supplies the real value; see `tests/fixtures/README.md`.
//! Nothing here is invented.

#![allow(dead_code)]

use std::path::PathBuf;

/// Hex sha256 stamped by `pending.ots`. TO BE FILLED IN BY THE USER.
pub const PENDING_SHA256_HEX: Option<&str> =
    Some("05c4f616a8e5310d19d938cfd769864d7f4ccdc2ca8b479b10af83564b097af9");

/// Hex sha256 stamped by `confirmed.ots`. TO BE FILLED IN BY THE USER.
pub const CONFIRMED_SHA256_HEX: Option<&str> =
    Some("03ba204e50d126e4674c005e04d82e84c21366780af1f43bd54a37816b6ab340");

/// Bitcoin block height in `confirmed.ots`. TO BE FILLED IN BY THE USER.
pub const CONFIRMED_BLOCK_HEIGHT: Option<u64> = Some(358391);

/// Merkle root hex of that block's header. TO BE FILLED IN BY THE USER.
pub const CONFIRMED_MERKLE_ROOT_HEX: Option<&str> =
    Some("007ee445d23ad061af4a36b809501fab1ac4f2d7e7a739817dd0cbb7ec661b8a");

pub const PENDING_FILE: &str = "pending.ots";
pub const CONFIRMED_FILE: &str = "confirmed.ots";

/// Path of a fixture file inside `tests/fixtures/`.
pub fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// Bytes of a fixture file, or `None` when the file is absent.
/// A file that exists but cannot be read is a real failure and panics.
pub fn fixture(name: &str) -> Option<Vec<u8>> {
    let path = fixture_path(name);
    if !path.exists() {
        return None;
    }
    Some(std::fs::read(&path).unwrap_or_else(|e| panic!("cannot read fixture {name}: {e}")))
}

/// Print a clear skip message. Call, then `return`, from a test.
pub fn skip(test: &str, missing: &str) {
    eprintln!(
        "skipped: {test}: {missing} is absent; supply it as described in tests/fixtures/README.md"
    );
}

/// Fixture bytes, or print a skip message and return `None`.
pub fn fixture_or_skip(test: &str, name: &str) -> Option<Vec<u8>> {
    let bytes = fixture(name);
    if bytes.is_none() {
        skip(test, name);
    }
    bytes
}

/// Decode a hex string; `None` if malformed.
pub fn hex_decode(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}
