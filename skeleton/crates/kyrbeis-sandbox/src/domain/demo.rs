// The fixed Demo_Ledger: a list of writes, hashed through the normal path.
// Rows are real payments from Bristol City Council's "Spend over £500" data for
// October 2026, published under the Open Government Licence v3.0.
use kyrbeis_ledger::domain::journal::{
    DocumentId, DocumentWrite, RevisionMeta, TableName, WriteOp,
};
use serde_json::json;

pub const TABLE: &str = "payments";
/// Journal sequence number of the revision the Tamper_Update changes.
pub const TAMPER_SEQ: u64 = 1;
pub const ORIGINAL_AMOUNT: &str = "409486";
pub const TAMPERED_AMOUNT: &str = "9409486";

const ACTOR: &str = "demo";
const REASON: &str = "demo data";

/// One published payment line: amounts are pence as a string, dates are pay dates.
struct Row {
    id: &'static str,
    party: &'static str,
    amount: &'static str,
    transaction: &'static str,
    date: &'static str,
}

const fn row(
    id: &'static str,
    party: &'static str,
    amount: &'static str,
    transaction: &'static str,
    date: &'static str,
) -> Row {
    Row {
        id,
        party,
        amount,
        transaction,
        date,
    }
}

/// Block 0, in journal order. Seq 1 is the payment the Tamper_Update changes.
const PAYMENTS: [Row; 11] = [
    row(
        "00000000-0000-4000-8000-0000000000a1",
        "Taylor Woodrow Infrastructure Limited",
        "145812547",
        "31315144",
        "2026-10-20",
    ),
    row(
        "00000000-0000-4000-8000-0000000000a2",
        "Royal Mail Group Ltd",
        ORIGINAL_AMOUNT,
        "31314067",
        "2026-10-12",
    ),
    row(
        "00000000-0000-4000-8000-0000000000a3",
        "Xerox (UK) Ltd",
        "24086415",
        "31315286",
        "2026-10-28",
    ),
    row(
        "00000000-0000-4000-8000-0000000000a4",
        "ETM Contractors Ltd",
        "17824338",
        "31310218",
        "2026-10-02",
    ),
    row(
        "00000000-0000-4000-8000-0000000000a5",
        "Grant Thornton UK LLP",
        "17274050",
        "31314275",
        "2026-10-26",
    ),
    row(
        "00000000-0000-4000-8000-0000000000a6",
        "Jacobs UK Ltd",
        "12286656",
        "31313637",
        "2026-10-21",
    ),
    row(
        "00000000-0000-4000-8000-0000000000a7",
        "Openreach Bt PLC",
        "7572584",
        "31310477",
        "2026-10-02",
    ),
    row(
        "00000000-0000-4000-8000-0000000000a8",
        "Vodafone Limited",
        "4269859",
        "31314696",
        "2026-10-26",
    ),
    row(
        "00000000-0000-4000-8000-0000000000a9",
        "Civica UK Limited",
        "4588750",
        "31312038",
        "2026-10-12",
    ),
    row(
        "00000000-0000-4000-8000-0000000000aa",
        "Symetri Limited",
        "130000",
        "31310595",
        "2026-10-06",
    ),
    row(
        "00000000-0000-4000-8000-0000000000ab",
        "3Gs Uk Ltd",
        "1533675",
        "31317014",
        "2026-10-15",
    ),
];

/// Block 1: the council's published reversal of the 3Gs payment, recorded as
/// its own credit line with the same transaction number.
const CREDIT: Row = row(
    "00000000-0000-4000-8000-0000000000ac",
    "3Gs Uk Ltd",
    "-1533675",
    "31317014",
    "2026-10-15",
);

fn put(row: &Row, at: &str) -> DocumentWrite {
    DocumentWrite {
        table: TableName::new(TABLE).expect("constant table name is valid"),
        document_id: DocumentId::new(row.id).expect("constant document id is valid"),
        expected_version: None,
        op: WriteOp::Put {
            data: json!({
                "amount": row.amount,
                "date": row.date,
                "party": row.party,
                "transaction": row.transaction,
            }),
        },
        meta: RevisionMeta {
            actor: ACTOR.to_string(),
            reason: Some(REASON.to_string()),
            at: at.to_string(),
        },
    }
}

/// Block 0 holds eleven payments (seq 0..10); block 1 records the credit (seq 11).
pub fn blocks(at: &str) -> Vec<Vec<DocumentWrite>> {
    vec![
        PAYMENTS.iter().map(|r| put(r, at)).collect(),
        vec![put(&CREDIT, at)],
    ]
}
