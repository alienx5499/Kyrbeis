//! The one real header: Bitcoin block 358391.

use kyrbeis_btc_headers::header::{block_hash, merkle_root, target_bits};
use kyrbeis_btc_headers::hexutil;

const HEX: &str = include_str!("fixtures/block-358391.hex");

fn header() -> [u8; 80] {
    let bytes = hexutil::decode(HEX.trim()).expect("fixture is lowercase hex");
    bytes.try_into().expect("80 bytes")
}

// proves HDR-2.4
#[test]
fn fixture_block_hash_is_in_explorer_order() {
    let want = "000000000000000003e892881a8cdcdc117c06d444057c98b6f04a9ee75a2319";
    assert_eq!(hexutil::encode(&block_hash(&header())), want);
}

// proves HDR-2.4, HDR-2.2
#[test]
fn fixture_merkle_root_is_in_raw_header_order() {
    let want = "007ee445d23ad061af4a36b809501fab1ac4f2d7e7a739817dd0cbb7ec661b8a";
    assert_eq!(hexutil::encode(&merkle_root(&header())), want);
}

// proves HDR-2.1
#[test]
fn one_changed_byte_changes_the_hash() {
    let mut h = header();
    h[79] ^= 1;
    assert_ne!(block_hash(&h), block_hash(&header()));
    assert_eq!(merkle_root(&h), merkle_root(&header()));
}

// proves HDR-2.1
#[test]
fn target_bits_reads_little_endian_bytes_72_to_76() {
    let h = header();
    assert_eq!(
        target_bits(&h),
        u32::from_le_bytes(h[72..76].try_into().unwrap())
    );
}

#[test]
fn hexutil_rejects_uppercase_odd_and_non_hex() {
    assert!(hexutil::decode("AB").is_err());
    assert!(hexutil::decode("abc").is_err());
    assert!(hexutil::decode("zz").is_err());
    assert_eq!(hexutil::decode("00ff").unwrap(), vec![0, 255]);
}

fn fixture_hash() -> kyrbeis_ledger::Hash {
    block_hash(&header())
}

// proves HDR-3.6, HDR-2.4
#[test]
fn accept_header_returns_fixture_fields() {
    use kyrbeis_btc_headers::accept::accept_header;
    let h = header();
    let got = accept_header(&h, &fixture_hash()).expect("fixture is valid");
    assert_eq!(got.block_hash, fixture_hash());
    assert_eq!(got.merkle_root, merkle_root(&h));
}

// proves HDR-3.2
#[test]
fn accept_header_rejects_one_changed_byte() {
    use kyrbeis_btc_headers::accept::accept_header;
    use kyrbeis_btc_headers::error::HeaderError;
    let mut h = header();
    h[79] ^= 1;
    assert_eq!(
        accept_header(&h, &fixture_hash()),
        Err(HeaderError::HashMismatch)
    );
}

// proves HDR-3.1
#[test]
fn accept_header_rejects_wrong_length() {
    use kyrbeis_btc_headers::accept::accept_header;
    use kyrbeis_btc_headers::error::HeaderError;
    let h = header();
    assert_eq!(
        accept_header(&h[..79], &fixture_hash()),
        Err(HeaderError::BadLength)
    );
    let mut long = h.to_vec();
    long.push(0);
    assert_eq!(
        accept_header(&long, &fixture_hash()),
        Err(HeaderError::BadLength)
    );
    assert_eq!(
        accept_header(&[], &fixture_hash()),
        Err(HeaderError::BadLength)
    );
}

// proves HDR-3.3, TST-1.3
#[test]
fn accept_header_rejects_hash_that_misses_its_bits() {
    use kyrbeis_btc_headers::accept::accept_header;
    use kyrbeis_btc_headers::error::HeaderError;
    let mut h = header();
    // bits 0x01010000 decodes to target 1: the recomputed hash cannot meet it.
    h[72..76].copy_from_slice(&0x0101_0000u32.to_le_bytes());
    let named = block_hash(&h);
    assert_eq!(accept_header(&h, &named), Err(HeaderError::BadPow));
}
