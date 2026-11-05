//! Property 6: the advisory lock key depends only on the ledger id. No database needed.
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_pg::__test_support::lock_key;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use sha2::{Digest as _, Sha256};

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_lock.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves PGJ-9
    #[test]
    fn lock_key_is_first_eight_sha256_bytes_big_endian(id in ".*") {
        let digest = Sha256::digest(id.as_bytes());
        let expected = i64::from_be_bytes(digest[..8].try_into().unwrap());
        let key = lock_key(&LedgerId::new(id.clone()));
        prop_assert_eq!(key, expected);
        // Equal ids always give equal keys.
        prop_assert_eq!(key, lock_key(&LedgerId::new(id)));
    }
}
