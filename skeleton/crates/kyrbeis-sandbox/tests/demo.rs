// Example tests for the Demo_Ledger and the sandbox constants.
// proves S1.1, S1.3, S1.5, S2.2
use kyrbeis_ledger::domain::journal::WriteOp;
use kyrbeis_sandbox::domain::demo::{ORIGINAL_AMOUNT, TABLE, TAMPER_SEQ, TAMPERED_AMOUNT, blocks};
use kyrbeis_sandbox::domain::error::SandboxError;
use kyrbeis_sandbox::domain::notice::{
    ID_PREFIX, NOTICE, PURGE_BATCH, PURGE_INTERVAL_SECS, TTL_SECS,
};

const AT: &str = "2026-01-01T00:00:00Z";

#[test]
fn blocks_have_eleven_payments_then_one_credit() {
    let b = blocks(AT);
    assert_eq!(b.len(), 2);
    assert_eq!(b[0].len(), 11);
    assert_eq!(b[1].len(), 1);
    for w in b.iter().flatten() {
        assert_eq!(w.table.as_str(), TABLE);
        assert_eq!(w.meta.actor, "demo");
        assert_eq!(w.meta.reason.as_deref(), Some("demo data"));
        assert_eq!(w.meta.at, AT);
        assert!(w.expected_version.is_none());
        assert!(matches!(w.op, WriteOp::Put { .. }));
    }
}

fn data(w: &kyrbeis_ledger::domain::journal::DocumentWrite) -> &serde_json::Value {
    match &w.op {
        WriteOp::Put { data } => data,
        WriteOp::Delete => panic!("put expected"),
    }
}

#[test]
fn seq_one_holds_original_amount_and_ids_are_fixed() {
    let b = blocks(AT);
    assert_eq!(TAMPER_SEQ, 1);
    let tampered = data(&b[0][TAMPER_SEQ as usize]);
    assert_eq!(tampered["amount"], ORIGINAL_AMOUNT);
    assert_eq!(tampered["party"], "Royal Mail Group Ltd");
    let ids: Vec<_> = b.iter().flatten().map(|w| w.document_id.as_str()).collect();
    let want: Vec<String> = [
        "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9", "aa", "ab", "ac",
    ]
    .iter()
    .map(|s| format!("00000000-0000-4000-8000-0000000000{s}"))
    .collect();
    assert_eq!(ids, want);
    let amounts: Vec<_> = b
        .iter()
        .flatten()
        .map(|w| data(w)["amount"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        amounts,
        [
            "145812547",
            "409486",
            "24086415",
            "17824338",
            "17274050",
            "12286656",
            "7572584",
            "4269859",
            "4588750",
            "130000",
            "1533675",
            "-1533675",
        ]
    );
    for w in b.iter().flatten() {
        let d = data(w);
        assert!(!d["party"].as_str().unwrap().is_empty());
        assert_eq!(d["transaction"].as_str().unwrap().len(), 8);
        assert!(d["date"].as_str().unwrap().starts_with("2026-10-"));
    }
}

#[test]
fn block_one_records_the_published_reversal_of_the_3gs_payment() {
    let b = blocks(AT);
    let (payment, credit) = (data(&b[0][10]), data(&b[1][0]));
    assert_eq!(payment["party"], "3Gs Uk Ltd");
    assert_eq!(credit["party"], payment["party"]);
    assert_eq!(credit["transaction"], "31317014");
    assert_eq!(credit["transaction"], payment["transaction"]);
    assert_eq!(credit["date"], "2026-10-15");
    assert_eq!(payment["amount"], "1533675");
    assert_eq!(credit["amount"], "-1533675");
}

#[test]
fn constants_have_the_designed_values() {
    assert_eq!(TABLE, "payments");
    assert_eq!(ORIGINAL_AMOUNT, "409486");
    assert_eq!(TAMPERED_AMOUNT, "9409486");
    assert_eq!(ID_PREFIX, "sandbox-");
    assert_eq!(TTL_SECS, 86_400);
    assert_eq!(PURGE_BATCH, 100);
    assert_eq!(PURGE_INTERVAL_SECS, 3600);
    assert!(NOTICE.contains("never anchored to Bitcoin"));
    assert!(NOTICE.contains("24 hours"));
    assert!(NOTICE.contains("does not prevent"));
}

#[test]
fn error_variants_exist_and_display() {
    for e in [
        SandboxError::Disabled,
        SandboxError::Store,
        SandboxError::TamperMismatch,
    ] {
        assert!(!e.to_string().is_empty());
    }
}
