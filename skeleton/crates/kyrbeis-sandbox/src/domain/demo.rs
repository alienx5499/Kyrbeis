// The fixed Demo_Ledger: a list of writes, hashed through the normal path.
use kyrbeis_ledger::domain::journal::{
    DocumentId, DocumentWrite, RevisionMeta, TableName, WriteOp,
};
use serde_json::json;

pub const TABLE: &str = "payments";
/// Journal sequence number of the revision the Tamper_Update changes.
pub const TAMPER_SEQ: u64 = 1;
pub const ORIGINAL_AMOUNT: &str = "1250000";
pub const TAMPERED_AMOUNT: &str = "9250000";

const ACTOR: &str = "demo";
const REASON: &str = "demo data";

/// (document id, party, amount in paisa) for each of the four puts, in journal order.
const ROWS: [(&str, &str, &str); 4] = [
    (
        "00000000-0000-4000-8000-0000000000a1",
        "Asha Traders",
        "4500000",
    ),
    (
        "00000000-0000-4000-8000-0000000000a2",
        "Bose Supplies",
        ORIGINAL_AMOUNT,
    ),
    (
        "00000000-0000-4000-8000-0000000000a3",
        "Chandra Foods",
        "780000",
    ),
    (
        "00000000-0000-4000-8000-0000000000a1",
        "Asha Traders",
        "4750000",
    ),
];

fn put(row: &(&str, &str, &str), at: &str, version: Option<u64>) -> DocumentWrite {
    use kyrbeis_ledger::domain::journal::Version;
    DocumentWrite {
        table: TableName::new(TABLE).expect("constant table name is valid"),
        document_id: DocumentId::new(row.0).expect("constant document id is valid"),
        expected_version: version.map(Version),
        op: WriteOp::Put {
            data: json!({ "amount": row.2, "party": row.1 }),
        },
        meta: RevisionMeta {
            actor: ACTOR.to_string(),
            reason: Some(REASON.to_string()),
            at: at.to_string(),
        },
    }
}

/// Block 0 holds three puts (seq 0..2); block 1 re-puts the first document (seq 3).
pub fn blocks(at: &str) -> Vec<Vec<DocumentWrite>> {
    vec![
        ROWS[..3].iter().map(|r| put(r, at, None)).collect(),
        vec![put(&ROWS[3], at, Some(0))],
    ]
}
