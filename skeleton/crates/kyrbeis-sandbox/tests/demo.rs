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
fn blocks_have_three_puts_then_one() {
    let b = blocks(AT);
    assert_eq!(b.len(), 2);
    assert_eq!(b[0].len(), 3);
    assert_eq!(b[1].len(), 1);
    for w in b.iter().flatten() {
        assert_eq!(w.table.as_str(), TABLE);
        assert_eq!(w.meta.actor, "demo");
        assert_eq!(w.meta.reason.as_deref(), Some("demo data"));
        assert_eq!(w.meta.at, AT);
        assert!(matches!(w.op, WriteOp::Put { .. }));
    }
}

#[test]
fn seq_one_holds_original_amount_and_block_one_reputs_first_document() {
    let b = blocks(AT);
    assert_eq!(TAMPER_SEQ, 1);
    let WriteOp::Put { data } = &b[0][TAMPER_SEQ as usize].op else {
        panic!("put expected")
    };
    assert_eq!(data["amount"], ORIGINAL_AMOUNT);
    assert_eq!(b[0][0].document_id, b[1][0].document_id);
    assert_eq!(
        b[0][0].document_id.as_str(),
        "00000000-0000-4000-8000-0000000000a1"
    );
    assert_eq!(
        b[0][1].document_id.as_str(),
        "00000000-0000-4000-8000-0000000000a2"
    );
    assert_eq!(
        b[0][2].document_id.as_str(),
        "00000000-0000-4000-8000-0000000000a3"
    );
    let amounts: Vec<_> = b
        .iter()
        .flatten()
        .map(|w| match &w.op {
            WriteOp::Put { data } => data["amount"].as_str().unwrap().to_string(),
            WriteOp::Delete => unreachable!(),
        })
        .collect();
    assert_eq!(amounts, ["4500000", "1250000", "780000", "4750000"]);
}

#[test]
fn constants_have_the_designed_values() {
    assert_eq!(TABLE, "payments");
    assert_eq!(ORIGINAL_AMOUNT, "1250000");
    assert_eq!(TAMPERED_AMOUNT, "9250000");
    assert_eq!(ID_PREFIX, "sandbox-");
    assert_eq!(TTL_SECS, 86_400);
    assert_eq!(PURGE_BATCH, 100);
    assert_eq!(PURGE_INTERVAL_SECS, 600);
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
