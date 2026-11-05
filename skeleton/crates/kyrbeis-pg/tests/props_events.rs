//! Property 2: event encoding round trip (PGJ-14.1, PGJ-14.2). Pure, no database.
use kyrbeis_ledger::domain::journal::{
    BlockHeight, Digest, DocumentId, JournalEvent, RevisionSeq, TableName, Version,
};
use kyrbeis_pg::__test_support::{decode_event, encode_event};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use serde_json::Value;

fn table() -> impl Strategy<Value = TableName> {
    "[a-z0-9_]{1,16}".prop_map(|s| TableName::new(&s).unwrap())
}

fn document_id() -> impl Strategy<Value = DocumentId> {
    any::<[u8; 16]>().prop_map(|b| {
        let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
        let id = format!(
            "{}-{}-4{}-a{}-{}",
            &h[..8],
            &h[8..12],
            &h[13..16],
            &h[17..20],
            &h[20..32]
        );
        DocumentId::new(&id).unwrap()
    })
}

fn event() -> impl Strategy<Value = JournalEvent> {
    prop_oneof![
        table().prop_map(|table| JournalEvent::TableCreated { table }),
        (any::<u64>(), any::<u64>(), any::<u64>()).prop_map(|(h, f, l)| {
            JournalEvent::BlockCommitted {
                height: BlockHeight(h),
                first_seq: RevisionSeq(f),
                last_seq: RevisionSeq(l),
            }
        }),
        (
            any::<u64>(),
            table(),
            document_id(),
            any::<u64>(),
            any::<[u8; 32]>()
        )
            .prop_map(|(seq, table, document_id, version, leaf_hash)| {
                JournalEvent::RevisionAppended {
                    seq: RevisionSeq(seq),
                    table,
                    document_id,
                    version: Version(version),
                    leaf_hash,
                }
            }),
        (any::<u64>(), any::<u64>(), any::<[u8; 32]>(), "[ -~]{0,30}").prop_map(
            |(tip, size, root, issued_at)| JournalEvent::DigestCreated {
                digest: Digest {
                    tip_seq: RevisionSeq(tip),
                    tree_size: size,
                    root,
                    issued_at,
                },
            }
        ),
    ]
}

fn is_hash_hex(v: &Value) -> bool {
    v.as_str()
        .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_events.txt"
        ))),
        ..ProptestConfig::default()
    })]

    // proves PGJ-14
    #[test]
    fn event_encoding_round_trip(e in event()) {
        let (kind, payload) = encode_event(&e);
        prop_assert_eq!(decode_event(kind, &payload).unwrap(), e.clone());

        let v: Value = serde_json::from_str(&payload).unwrap();
        let hash_keys: &[&str] = match &e {
            JournalEvent::RevisionAppended { .. } => &["leaf_hash"],
            JournalEvent::DigestCreated { .. } => &["root"],
            _ => &[],
        };
        for k in hash_keys {
            prop_assert!(is_hash_hex(&v[*k]), "{} not 64 lowercase hex", k);
        }
    }
}
