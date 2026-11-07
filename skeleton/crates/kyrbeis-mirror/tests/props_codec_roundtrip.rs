//! Property 6: line codec round trip.
// Feature: headers-and-mirror, Property 6
use kyrbeis_anchoring::app::mirror::MirrorEntry;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_mirror::codec::{decode_line, encode_line};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn entry_strategy() -> impl Strategy<Value = MirrorEntry> {
    (
        any::<String>(),
        any::<String>(),
        any::<u64>(),
        any::<[u8; 32]>(),
        any::<String>(),
        proptest::option::of(proptest::collection::vec(any::<u8>(), 0..64)),
    )
        .prop_map(
            |(ledger, digest_id, tree_size, root, issued_at, ots)| MirrorEntry {
                ledger: LedgerId::new(ledger),
                digest_id: DigestId::new(digest_id),
                tree_size,
                root,
                issued_at,
                ots,
            },
        )
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 512,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_codec_roundtrip.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves MIR-4.1
    // proves MIR-4.2
    #[test]
    fn line_codec_round_trips_without_ots_or_uppercase_hex(e in entry_strategy()) {
        let line = encode_line(&e);

        // MIR-4.1: round trip equals the entry with ots set to None.
        let mut expected = e.clone();
        expected.ots = None;
        prop_assert_eq!(decode_line(&line), Ok(expected));
        prop_assert!(!line.contains('\n'));

        // Inspect the structure so arbitrary unicode in strings cannot confuse the checks.
        let value: serde_json::Value = serde_json::from_str(&line).unwrap();
        let obj = value.as_object().unwrap();
        let keys: Vec<&str> = obj.keys().map(String::as_str).collect();
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        prop_assert_eq!(sorted, vec!["digest_id", "issued_at", "ledger", "root", "tree_size"]);
        prop_assert!(!obj.contains_key("ots"));

        // MIR-4.2: root is exactly 64 lowercase hex characters.
        let root = obj["root"].as_str().unwrap();
        prop_assert_eq!(root.len(), 64);
        prop_assert!(root.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    }
}
