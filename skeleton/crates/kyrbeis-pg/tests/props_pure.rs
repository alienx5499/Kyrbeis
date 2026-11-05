//! Pure code in `kyrbeis-pg`: no database needed. 3.2 to 3.4 extend this file.
use kyrbeis_ledger::domain::journal::{
    BlockHeight, Digest, DocumentId, JournalEvent, LedgerId, RevisionSeq, TableName, Version,
};
use kyrbeis_pg::__test_support::*;
use proptest::prelude::*;
use sha2::{Digest as _, Sha256};

const UUID: &str = "123e4567-e89b-42d3-a456-426614174000";

#[test]
fn lock_key_known_answer() {
    // SHA-256("ledger") starts 6ee1 ...; computed independently of lock_key.
    let d = Sha256::digest(b"ledger");
    let expected = i64::from_be_bytes(d[..8].try_into().unwrap());
    assert_eq!(lock_key(&LedgerId::new("ledger".into())), expected);
    // SHA-256("") = e3b0c44298fc1c14...
    assert_eq!(
        lock_key(&LedgerId::new(String::new())),
        0xe3b0c44298fc1c14u64 as i64
    );
}

#[test]
fn event_round_trip_examples() {
    let t = TableName::new("invoices").unwrap();
    let events = [
        JournalEvent::TableCreated { table: t.clone() },
        JournalEvent::BlockCommitted {
            height: BlockHeight(0),
            first_seq: RevisionSeq(0),
            last_seq: RevisionSeq(u64::MAX),
        },
        JournalEvent::RevisionAppended {
            seq: RevisionSeq(3),
            table: t,
            document_id: DocumentId::new(UUID).unwrap(),
            version: Version(1),
            leaf_hash: [0xab; 32],
        },
        JournalEvent::DigestCreated {
            digest: Digest {
                tip_seq: RevisionSeq(2),
                tree_size: 3,
                root: [7; 32],
                issued_at: "2026-01-01T00:00:00Z".into(),
            },
        },
    ];
    for e in events {
        let (kind, payload) = encode_event(&e);
        assert_eq!(decode_event(kind, &payload).unwrap(), e);
    }
}

#[test]
fn checked_conversions() {
    assert!(u64_from_db(-1).is_err());
    assert_eq!(u64_from_db(5).unwrap(), 5);
    assert!(i64_to_db(u64::MAX).is_err());
    assert_eq!(i64_to_db(7).unwrap(), 7);
    assert!(hash_from_db(&[0; 31]).is_err());
    assert!(decode_hash(&"G".repeat(64)).is_none());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]
    // proves PGJ-14
    #[test]
    fn hex_round_trip(h in any::<[u8; 32]>()) {
        let s = encode_hash(&h);
        prop_assert_eq!(s.len(), 64);
        prop_assert_eq!(decode_hash(&s), Some(h));
    }
}
