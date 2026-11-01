mod common;

use common::*;
use kyrbeis_hash::{HashError, Op, PreimageInput, canonical_preimage, leaf_hash, node_hash};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, FileFailurePersistence};
use serde_json::{Value, json};
use unicode_normalization::UnicodeNormalization;

// proves HSH-7.5, HSH-7.6 (round trip and idempotence)
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties_more.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn round_trip_and_idempotence(input in arb_preimage_input()) {
        let canonical_bytes = canonical_preimage(&input)?;

        let parsed: Value = serde_json::from_slice(&canonical_bytes)
            .expect("canonical bytes must be valid JSON");

        // Feeding the parsed data back in must reproduce the exact same bytes.
        if let Some(data) = parsed.get("data").filter(|d| !d.is_null()) {
            let again = PreimageInput { data: Some(data.clone()), ..input.clone() };
            prop_assert_eq!(canonical_preimage(&again)?, canonical_bytes);
        }
    }
}

// proves HSH-7.7 (keys sorted at every depth)
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties_more.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn keys_sorted_at_every_depth(input in arb_preimage_input()) {
        let text = String::from_utf8(canonical_preimage(&input)?).unwrap();
        for keys in object_keys_in_order(&text) {
            prop_assert!(strictly_utf16_sorted(&keys), "keys not in UTF-16 order: {:?}", keys);
        }
    }
}

// proves HSH-7.8 (determinism)
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties_more.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn determinism(input in arb_preimage_input()) {
        let bytes1 = canonical_preimage(&input)?;
        let bytes2 = canonical_preimage(&input)?;
        prop_assert_eq!(&bytes1, &bytes2);

        let hash1 = leaf_hash(&bytes1);
        let hash2 = leaf_hash(&bytes2);
        prop_assert_eq!(hash1, hash2);
    }
}

// proves HSH-7.9 (escaping)
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties_more.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn escaping(s in any::<String>()) {
        let input = with_data(json!({"text": s.clone()}));
        if let Ok(canonical_bytes) = canonical_preimage(&input) {
            let canonical_str = String::from_utf8(canonical_bytes).unwrap();

            for byte in canonical_str.bytes() {
                prop_assert!(byte >= 0x20 || byte == b'\t' || byte == b'\n' || byte == b'\r',
                    "Found raw control byte: 0x{:02x}", byte);
            }

            let parsed: Value = serde_json::from_str(&canonical_str).unwrap();
            let parsed_text = parsed.get("data").unwrap().get("text").unwrap().as_str().unwrap();
            let normalized: String = s.chars().nfc().collect();
            prop_assert_eq!(parsed_text, normalized);
        }
    }
}

// proves HSH-8.9
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties_more.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn leaf_and_node_hashes_differ(bytes in prop::collection::vec(any::<u8>(), 64..=64)) {
        let leaf = leaf_hash(&bytes);
        let mut left = [0u8; 32];
        let mut right = [0u8; 32];
        left.copy_from_slice(&bytes[..32]);
        right.copy_from_slice(&bytes[32..64]);
        let node = node_hash(&left, &right);
        prop_assert_ne!(leaf, node);
    }
}

// proves HSH-2.4
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties_more.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn delete_rejects_non_null_data(data in arb_json_value_safe()) {
        let mut input = base_input();
        input.op = Op::Delete;
        input.data = Some(data);

        let result = canonical_preimage(&input);
        prop_assert!(matches!(result, Err(HashError::DataOnDelete)));
    }
}

// proves HSH-2.5
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties_more.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn put_requires_data(seed in arb_safe_u64()) {
        let mut input = base_input();
        input.seq = seed;
        input.data = None;

        let result = canonical_preimage(&input);
        prop_assert!(matches!(result, Err(HashError::MissingDataOnPut)));
    }
}

// proves HSH-2.2, HSH-2.3, HSH-8.5
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties_more.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn invalid_document_ids_rejected(bad_id in prop::string::string_regex("[^-a-f0-9]{5,20}").unwrap()) {
        let mut input = base_input();
        input.document_id = bad_id;

        let result = canonical_preimage(&input);
        prop_assert!(matches!(result, Err(HashError::InvalidDocumentId)));
    }
}
