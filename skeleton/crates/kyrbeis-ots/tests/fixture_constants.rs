//! Checks the shape of whatever fixtures and constants have been supplied.
//! Skips with a message for anything absent (ANC-15).

mod common;

use common::*;

#[test]
fn supplied_hex_constants_are_32_byte_hex() {
    let all = [
        ("PENDING_SHA256_HEX", PENDING_SHA256_HEX),
        ("CONFIRMED_SHA256_HEX", CONFIRMED_SHA256_HEX),
        ("CONFIRMED_MERKLE_ROOT_HEX", CONFIRMED_MERKLE_ROOT_HEX),
    ];
    for (name, value) in all {
        match value {
            None => skip("supplied_hex_constants_are_32_byte_hex", name),
            Some(h) => {
                let bytes = hex_decode(h).unwrap_or_else(|| panic!("{name} is not hex"));
                assert_eq!(bytes.len(), 32, "{name} must be 32 bytes");
            }
        }
    }
}

#[test]
fn supplied_fixture_files_are_not_empty() {
    for name in [PENDING_FILE, CONFIRMED_FILE] {
        if let Some(bytes) = fixture_or_skip("supplied_fixture_files_are_not_empty", name) {
            assert!(!bytes.is_empty(), "{name} is empty");
        }
    }
}
