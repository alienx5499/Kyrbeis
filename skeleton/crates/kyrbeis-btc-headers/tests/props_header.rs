//! Property 1: header fields.

use kyrbeis_btc_headers::header::{block_hash, merkle_root};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use sha2::{Digest, Sha256};

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_header.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // Feature: headers-and-mirror, Property 1
    // proves HDR-2.1
    #[test]
    fn merkle_root_is_bytes_36_to_68_unchanged(bytes in prop::collection::vec(any::<u8>(), 80)) {
        let h: [u8; 80] = bytes.clone().try_into().unwrap();
        prop_assert_eq!(&merkle_root(&h)[..], &bytes[36..68]);
    }

    // Feature: headers-and-mirror, Property 1
    // proves HDR-2.2
    // proves HDR-2.3
    #[test]
    fn block_hash_is_reversed_double_sha256(bytes in prop::collection::vec(any::<u8>(), 80)) {
        let h: [u8; 80] = bytes.clone().try_into().unwrap();
        let first = Sha256::digest(&bytes);
        let mut expected: [u8; 32] = Sha256::digest(first).into();
        expected.reverse();
        prop_assert_eq!(block_hash(&h), expected);
    }
}
