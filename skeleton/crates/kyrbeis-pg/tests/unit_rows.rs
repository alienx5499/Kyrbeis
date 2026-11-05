//! Unit tests for row conversion and decode failures (PGJ-16.1, PGJ-16.2).
use kyrbeis_ledger::AppError;
use kyrbeis_pg::__test_support::{
    RevisionRow, decode_event, document_from_db, hash_from_db, i64_to_db, table_from_db,
    u64_from_db,
};

fn bad_row() -> AppError {
    AppError::Store("bad stored row".into())
}

fn bad_event() -> AppError {
    AppError::Store("bad outbox event".into())
}

fn good_row() -> RevisionRow {
    RevisionRow {
        seq: 0,
        table_name: "invoices".into(),
        document_id: "00000000-0000-4000-8000-000000000001".into(),
        version: 0,
        deleted: false,
        canonical_bytes: vec![1, 2, 3],
        leaf_hash: vec![7; 32],
    }
}

const HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[test]
fn good_row_converts() {
    let rec = good_row().into_record().expect("valid row");
    assert_eq!(rec.canonical_bytes, vec![1, 2, 3]);
    assert_eq!(rec.leaf_hash, [7u8; 32]);
}

#[test]
fn negative_bigint_is_bad_row() {
    assert_eq!(u64_from_db(-1), Err(bad_row()));
    assert_eq!(u64_from_db(i64::MIN), Err(bad_row()));
    assert_eq!(u64_from_db(0), Ok(0));
    for field in 0..2 {
        let mut row = good_row();
        if field == 0 {
            row.seq = -1
        } else {
            row.version = -1
        }
        assert_eq!(row.into_record().unwrap_err(), bad_row());
    }
}

#[test]
fn u64_above_i64_max_is_out_of_range() {
    let err = AppError::Store("value out of range".into());
    assert_eq!(i64_to_db(i64::MAX as u64 + 1), Err(err.clone()));
    assert_eq!(i64_to_db(u64::MAX), Err(err));
    assert_eq!(i64_to_db(i64::MAX as u64), Ok(i64::MAX));
}

#[test]
fn wrong_hash_length_is_bad_row() {
    for len in [0usize, 31, 33, 64] {
        assert_eq!(hash_from_db(&vec![0; len]), Err(bad_row()));
        let mut row = good_row();
        row.leaf_hash = vec![0; len];
        assert_eq!(row.into_record().unwrap_err(), bad_row());
    }
    assert_eq!(hash_from_db(&[9; 32]), Ok([9u8; 32]));
}

#[test]
fn bad_ids_in_rows_are_bad_row() {
    assert_eq!(table_from_db("").unwrap_err(), bad_row());
    assert_eq!(document_from_db("").unwrap_err(), bad_row());
    let mut row = good_row();
    row.table_name = String::new();
    assert_eq!(row.into_record().unwrap_err(), bad_row());
    let mut row = good_row();
    row.document_id = String::new();
    assert_eq!(row.into_record().unwrap_err(), bad_row());
}

#[test]
fn unknown_kind_is_bad_event() {
    assert_eq!(decode_event("Nope", "{}").unwrap_err(), bad_event());
    assert_eq!(decode_event("", "{}").unwrap_err(), bad_event());
}

#[test]
fn non_object_or_invalid_json_is_bad_event() {
    assert_eq!(
        decode_event("TableCreated", "not json").unwrap_err(),
        bad_event()
    );
    assert_eq!(
        decode_event("TableCreated", "[1]").unwrap_err(),
        bad_event()
    );
}

#[test]
fn missing_fields_are_bad_event() {
    let cases = [
        ("TableCreated", "{}"),
        ("BlockCommitted", r#"{"height":0,"first_seq":0}"#),
        (
            "RevisionAppended",
            r#"{"seq":0,"table":"invoices","document_id":"doc1","version":0}"#,
        ),
        (
            "DigestCreated",
            r#"{"tip_seq":0,"tree_size":1,"issued_at":"x"}"#,
        ),
    ];
    for (kind, payload) in cases {
        assert_eq!(
            decode_event(kind, payload).unwrap_err(),
            bad_event(),
            "{kind}"
        );
    }
}

#[test]
fn wrong_field_types_are_bad_event() {
    let payload = r#"{"height":"0","first_seq":0,"last_seq":0}"#;
    assert_eq!(
        decode_event("BlockCommitted", payload).unwrap_err(),
        bad_event()
    );
    let payload = r#"{"height":-1,"first_seq":0,"last_seq":0}"#;
    assert_eq!(
        decode_event("BlockCommitted", payload).unwrap_err(),
        bad_event()
    );
}

#[test]
fn bad_hex_is_bad_event() {
    let short = &HASH[..62];
    let upper = "A".repeat(64);
    let nonhex = "g".repeat(64);
    for bad in [short, upper.as_str(), nonhex.as_str(), ""] {
        let payload = format!(
            r#"{{"seq":0,"table":"invoices","document_id":"doc1","version":0,"leaf_hash":"{bad}"}}"#
        );
        assert_eq!(
            decode_event("RevisionAppended", &payload).unwrap_err(),
            bad_event()
        );
        let payload = format!(r#"{{"tip_seq":0,"tree_size":1,"root":"{bad}","issued_at":"x"}}"#);
        assert_eq!(
            decode_event("DigestCreated", &payload).unwrap_err(),
            bad_event()
        );
    }
}

#[test]
fn bad_ids_in_events_are_bad_event() {
    assert_eq!(
        decode_event("TableCreated", r#"{"table":""}"#).unwrap_err(),
        bad_event()
    );
    let payload = format!(
        r#"{{"seq":0,"table":"invoices","document_id":"","version":0,"leaf_hash":"{HASH}"}}"#
    );
    assert_eq!(
        decode_event("RevisionAppended", &payload).unwrap_err(),
        bad_event()
    );
    let payload =
        format!(r#"{{"seq":0,"table":"","document_id":"doc1","version":0,"leaf_hash":"{HASH}"}}"#);
    assert_eq!(
        decode_event("RevisionAppended", &payload).unwrap_err(),
        bad_event()
    );
}
