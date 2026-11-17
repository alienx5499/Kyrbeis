//! Property 4 (hardening): canonical output is ordered and clean.
use crate::common::*;
use kyrbeis_hash::{Meta, PreimageInput, canonical_preimage};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, FileFailurePersistence};
use serde_json::{Map, Value};
use unicode_normalization::UnicodeNormalization;

/// Key char: ASCII, a BMP char above the surrogate range (U+E000..U+FFFD),
/// or a char outside the BMP. UTF-16 order and code point order disagree
/// between the last two groups.
fn arb_order_char() -> impl Strategy<Value = char> {
    prop_oneof![
        proptest::char::range('a', 'z'),
        proptest::char::range('\u{E000}', '\u{FFFD}'),
        proptest::char::range('\u{10000}', '\u{1FFFF}'),
    ]
}

fn arb_order_key() -> impl Strategy<Value = String> {
    prop::collection::vec(arb_order_char(), 1..4)
        .prop_map(|chars| chars.into_iter().collect::<String>().nfc().collect())
}

/// Object whose keys always include one BMP key above U+E000 and one astral key,
/// so code point order and UTF-16 order differ in every generated object.
fn arb_order_object() -> impl Strategy<Value = Value> {
    prop::collection::btree_map(arb_order_key(), 0i64..100, 0..6).prop_map(|map| {
        let mut obj = Map::new();
        obj.insert("\u{FF5E}".to_string(), Value::from(1));
        obj.insert("\u{1F600}".to_string(), Value::from(2));
        for (k, v) in map {
            obj.insert(k, Value::from(v));
        }
        Value::Object(obj)
    })
}

// proves HSH-1.2, HSH-7.7 and H10.6 (UTF-16 key order, not code point order)
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/canonical_order.txt"))),
        ..ProptestConfig::default()
    })]
    #[test]
    fn canonical_top_level_keys_appear_in_utf16_order(
        data in arb_order_object(),
        actor in arb_order_key(),
    ) {
        let input = PreimageInput {
            meta: Meta { actor, ..base_input().meta },
            ..with_data(data)
        };
        let text = canonical_str(&input);
        let objects = object_keys_in_order(&text);
        // The data object, the meta object and the top-level object.
        prop_assert!(objects.len() >= 3);
        for keys in &objects {
            let mut expected = keys.clone();
            expected.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            prop_assert_eq!(keys, &expected);
        }
        // The top-level object is the last one closed.
        let top = objects.last().unwrap();
        let names: Vec<&str> = top.iter().map(String::as_str).collect();
        prop_assert_eq!(
            names,
            vec!["block_height", "data", "document_id", "ledger", "meta", "op", "seq", "table", "v", "version"]
        );
        // The data object holds both tell-tale keys in UTF-16 order: astral first.
        let data_keys = objects
            .iter()
            .find(|k| k.contains(&"\u{1F600}".to_string()))
            .unwrap();
        let astral = data_keys.iter().position(|k| k == "\u{1F600}").unwrap();
        let bmp = data_keys.iter().position(|k| k == "\u{FF5E}").unwrap();
        prop_assert!(astral < bmp, "astral key must precede U+FF5E in UTF-16 order");
    }
}

/// Strings built mostly of control characters, plus ordinary text.
fn arb_control_string() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        prop::collection::vec(
            prop_oneof![
                proptest::char::range('\u{0}', '\u{1F}'),
                proptest::char::range('a', 'z')
            ],
            0..12
        )
        .prop_map(|cs| cs.into_iter().collect::<String>()),
    ]
}

// proves HSH-1.4, HSH-1.5, HSH-1.6 and H10.6 (no raw byte below 0x20)
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/regressions/canonical_order.txt"))),
        ..ProptestConfig::default()
    })]
    #[test]
    fn escaping_property_forbids_raw_control_bytes(
        value in arb_control_string(),
        key in arb_control_string(),
        actor in arb_control_string(),
    ) {
        // Every control character appears in each run, so no character is left to chance.
        let all_controls: String = ('\u{0}'..='\u{1F}').collect();
        let mut obj = Map::new();
        obj.insert(key, Value::String(value));
        obj.insert(format!("all{all_controls}"), Value::String(all_controls));
        let input = PreimageInput {
            meta: Meta { actor, ..base_input().meta },
            ..with_data(Value::Object(obj))
        };
        // Strings that fail a rule (for example a key collision) are not the subject here.
        if let Ok(bytes) = canonical_preimage(&input) {
            for byte in &bytes {
                prop_assert!(*byte >= 0x20, "raw control byte 0x{:02x}", byte);
            }
        }
    }
}
