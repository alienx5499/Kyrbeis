mod common;

use common::*;
use kyrbeis_hash::{HashError, canonical_preimage, leaf_hash};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, FileFailurePersistence};
use serde_json::{Map, Value, json};
use unicode_normalization::UnicodeNormalization;

// proves HSH-1.1, HSH-1.2, HSH-7.1
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn key_order_independence(
        pairs in prop::collection::btree_map(arb_nfc_key(), arb_safe_int(), 1..=12)
            .prop_flat_map(|m| Just(m.into_iter().collect::<Vec<_>>()).prop_shuffle())
    ) {
        let forward: Map<String, Value> = pairs.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
        let backward: Map<String, Value> = pairs.iter().rev().map(|(k, v)| (k.clone(), json!(v))).collect();
        let canon1 = canonical_preimage(&with_data(Value::Object(forward)))?;
        let canon2 = canonical_preimage(&with_data(Value::Object(backward)))?;
        prop_assert_eq!(&canon1, &canon2);

        // The data object is the first object closed in the output; check its real written order.
        let text = String::from_utf8(canon1).unwrap();
        let objects = object_keys_in_order(&text);
        prop_assert_eq!(objects[0].len(), pairs.len());
        for keys in &objects {
            prop_assert!(strictly_utf16_sorted(keys), "keys not in UTF-16 order: {:?}", keys);
        }
    }
}

// proves HSH-1.3, HSH-7.2
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn unicode_normalization_independence(base in arb_mixed_string()) {
        let nfd_str: String = base.nfd().collect();
        let nfc_str: String = base.nfc().collect();

        let input_key_nfd = with_data(json!({nfd_str.clone(): "value"}));
        let input_key_nfc = with_data(json!({nfc_str.clone(): "value"}));

        let hash_key_nfd = leaf_hash(&canonical_preimage(&input_key_nfd).unwrap());
        let hash_key_nfc = leaf_hash(&canonical_preimage(&input_key_nfc).unwrap());
        prop_assert_eq!(hash_key_nfd, hash_key_nfc);

        let input_val_nfd = with_data(json!({"key": nfd_str}));
        let input_val_nfc = with_data(json!({"key": nfc_str}));

        let hash_val_nfd = leaf_hash(&canonical_preimage(&input_val_nfd).unwrap());
        let hash_val_nfc = leaf_hash(&canonical_preimage(&input_val_nfc).unwrap());
        prop_assert_eq!(hash_val_nfd, hash_val_nfc);
    }
}

// proves HSH-1.1, HSH-7.3
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn no_extraneous_whitespace(input in arb_preimage_input()) {
        if let Ok(bytes) = canonical_preimage(&input) {
            let canonical_str = String::from_utf8(bytes).unwrap();
            let mut in_string = false;
            let mut escape_next = false;

            for ch in canonical_str.chars() {
                if escape_next {
                    escape_next = false;
                    continue;
                }
                if ch == '\\' && in_string {
                    escape_next = true;
                    continue;
                }
                if ch == '"' {
                    in_string = !in_string;
                    continue;
                }
                if !in_string {
                    prop_assert!(ch != ' ' && ch != '\n', "Found whitespace outside string");
                }
            }
        }
    }
}

// proves HSH-1.8, HSH-8.1
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn floats_rejected(f in any::<f64>().prop_filter("finite", |f| f.is_finite())) {
        let input = with_data(json!({"val": f}));
        let result = canonical_preimage(&input);
        prop_assert!(matches!(result, Err(HashError::FloatNotAllowed)));
    }
}

// proves HSH-1.9, HSH-8.2, HSH-8.3, HSH-8.4
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn integers_outside_safe_range_rejected(i in prop_oneof![
        (9_007_199_254_740_992i64..=i64::MAX),
        (i64::MIN..=-9_007_199_254_740_992i64),
    ]) {
        let input = with_data(json!({"n": i}));
        let result = canonical_preimage(&input);
        prop_assert!(matches!(result, Err(HashError::IntegerOutOfRange)));
    }
}

// proves HSH-7.4, HSH-10.2
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/properties.txt"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn canonical_preimage_never_panics(input in arb_wild_preimage_input()) {
        let _ = canonical_preimage(&input);
    }
}
