//! Examples for the journal value types (JRN-1.1 to JRN-1.4).

mod common;

use kyrbeis_hash::HashError;
use kyrbeis_ledger::domain::journal::{
    BlockHeight, DigestId, DocumentId, DocumentWrite, JournalError, LedgerId, RevisionMeta,
    RevisionSeq, TableName, Version, WriteOp,
};
use serde_json::json;

const GOOD_DOC: &str = "01920000-0000-7000-8000-000000000001";

fn meta() -> RevisionMeta {
    RevisionMeta {
        actor: "asha".to_string(),
        reason: None,
        at: "2026-11-01T00:00:00Z".to_string(),
    }
}

// JRN-1.2
#[test]
fn table_name_accepts_lowercase_digits_underscore() {
    for ok in ["a", "invoices", "a_1", "0", "_", "x_y_z_9"] {
        assert_eq!(
            TableName::new(ok).map(|t| t.as_str().to_string()),
            Ok(ok.to_string())
        );
    }
}

// JRN-1.2
#[test]
fn table_name_length_limits() {
    assert_eq!(TableName::new(""), Err(JournalError::InvalidTableName));
    assert!(TableName::new(&"a".repeat(63)).is_ok());
    assert_eq!(
        TableName::new(&"a".repeat(64)),
        Err(JournalError::InvalidTableName)
    );
}

// JRN-1.2
#[test]
fn table_name_rejects_other_characters() {
    for bad in ["Invoices", "a-b", "a b", "a.b", "é", "a\n", "日本"] {
        assert_eq!(
            TableName::new(bad),
            Err(JournalError::InvalidTableName),
            "{bad:?}"
        );
    }
}

// JRN-1.3
#[test]
fn document_id_accepts_lowercase_uuid() {
    let id = DocumentId::new(GOOD_DOC).expect("valid");
    assert_eq!(id.as_str(), GOOD_DOC);
}

// JRN-1.3
#[test]
fn document_id_error_is_passed_on_as_hash() {
    // GOOD_DOC has no hex letters, so uppercase a UUID that does.
    let upper = "0192abcd-0000-7000-8000-00000000000f".to_uppercase();
    for bad in [
        "",
        "not-a-uuid",
        upper.as_str(),
        "0192000000007000800000000000000",
    ] {
        assert_eq!(
            DocumentId::new(bad),
            Err(JournalError::Hash(HashError::InvalidDocumentId)),
            "{bad:?}"
        );
    }
}

// JRN-1.1
#[test]
fn counters_and_ids_keep_their_values_and_order() {
    assert!(RevisionSeq(1) < RevisionSeq(2));
    assert!(BlockHeight(0) < BlockHeight(1));
    assert!(Version(3) > Version(2));
    assert_eq!(LedgerId::new("demo".to_string()).as_str(), "demo");
    assert_eq!(DigestId::new("d-1".to_string()).as_str(), "d-1");
    assert!(TableName::new("a").unwrap() < TableName::new("b").unwrap());
}

// JRN-1.1
#[test]
fn write_op_and_document_write_hold_their_fields() {
    let put = DocumentWrite {
        table: TableName::new("invoices").unwrap(),
        document_id: DocumentId::new(GOOD_DOC).unwrap(),
        expected_version: None,
        op: WriteOp::Put {
            data: json!({"total": "11800000"}),
        },
        meta: meta(),
    };
    let del = DocumentWrite {
        expected_version: Some(Version(0)),
        op: WriteOp::Delete,
        ..put.clone()
    };
    assert_eq!(put.expected_version, None);
    assert_eq!(del.expected_version, Some(Version(0)));
    assert!(matches!(put.op, WriteOp::Put { ref data } if data["total"] == "11800000"));
    assert_eq!(del.op, WriteOp::Delete);
    assert_ne!(put, del);
    assert_eq!(put.meta.reason, None);
}

// JRN-1.1: the error type carries the variants the later tasks need.
#[test]
fn journal_error_has_every_variant() {
    use JournalError::*;
    let all = [
        EmptyBlock,
        UnknownTable,
        TableExists,
        InvalidTableName,
        VersionConflict,
        WriteAfterDelete,
        DeleteMissing,
        DuplicateDocumentInBlock,
        EmptyLedger,
        Hash(HashError::FloatNotAllowed),
        Merkle(kyrbeis_ledger::MerkleError::InvalidRange),
    ];
    for (i, a) in all.iter().enumerate() {
        for (j, b) in all.iter().enumerate() {
            assert_eq!(a == b, i == j);
        }
    }
}
