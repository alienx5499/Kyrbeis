//! Example-level scaffolding for `accept_header`. Properties 3 and 4 are
//! written in later tasks.

use kyrbeis_btc_headers::accept::accept_header;
use kyrbeis_btc_headers::error::HeaderError;
use kyrbeis_btc_headers::header::block_hash;

// proves HDR-3.1
#[test]
fn zero_bytes_of_wrong_length_are_bad_length() {
    assert_eq!(
        accept_header(&[0u8; 81], &[0u8; 32]),
        Err(HeaderError::BadLength)
    );
}

// proves HDR-3.2
#[test]
fn hash_mismatch_is_reported_before_pow() {
    // All-zero header has bits 0 (BadPow), but the wrong name must win.
    assert_eq!(
        accept_header(&[0u8; 80], &[1u8; 32]),
        Err(HeaderError::HashMismatch)
    );
}

// proves HDR-3.3
#[test]
fn all_zero_header_with_matching_name_is_bad_pow() {
    let h = [0u8; 80];
    assert_eq!(accept_header(&h, &block_hash(&h)), Err(HeaderError::BadPow));
}

// proves HDR-3.6
#[test]
fn easy_target_header_is_accepted_with_matching_name() {
    let mut h = [0u8; 80];
    // 0x207fffff: target about 2^255; try nonces until the hash meets it.
    h[72..76].copy_from_slice(&0x207f_ffffu32.to_le_bytes());
    for nonce in 0u32..64 {
        h[76..80].copy_from_slice(&nonce.to_le_bytes());
        let name = block_hash(&h);
        if let Ok(b) = accept_header(&h, &name) {
            assert_eq!(b.block_hash, name);
            return;
        }
    }
    panic!("no nonce under 64 met a 2^255 target");
}
