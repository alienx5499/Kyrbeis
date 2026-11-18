//! Read wrappers: each reads through its store and never writes.
//! proves V1.1, V1.2, V-LAY.3
use crate::support::build::build;
use crate::support::counting::Counting;
use crate::support::headers::ScriptedHeaders;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::AppError;
use kyrbeis_verification::app::{
    AnchorRead, DigestRead, HeaderRead, JournalRead, MirrorRead, ReadAnchors, ReadDigests,
    ReadHeaders, ReadJournal, ReadMirror, VerifyError,
};

#[tokio::test]
async fn journal_wrapper_reads_all_revisions_without_writing() {
    let b = build().await;
    let (rows, undecodable) = ReadJournal(&b.journal)
        .revisions(&b.ledger)
        .await
        .expect("read");
    assert_eq!(rows.len(), 2);
    assert!(undecodable.is_empty());
    assert_eq!(b.journal.counts.writes(), 0);
    assert!(b.journal.counts.reads() > 0);
}

#[tokio::test]
async fn digest_wrapper_lists_without_writing() {
    let b = build().await;
    let list = ReadDigests(&b.digests)
        .digests(&b.ledger)
        .await
        .expect("read");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].0, b.digest_id);
    assert_eq!(b.digests.counts.writes(), 0);
    assert!(b.digests.counts.reads() > 0);
}

#[tokio::test]
async fn anchor_wrapper_gets_without_writing() {
    let b = build().await;
    let found = ReadAnchors(&b.anchors)
        .anchor(&b.digest_id)
        .await
        .expect("read");
    assert!(found.is_some());
    assert_eq!(b.anchors.counts.writes(), 0);
    assert!(b.anchors.counts.reads() > 0);
}

#[tokio::test]
async fn mirror_wrapper_lists_without_writing() {
    let b = build().await;
    let entries = ReadMirror(&b.mirror)
        .entries(&b.ledger)
        .await
        .expect("read");
    assert_eq!(entries.len(), 1);
    assert_eq!(b.mirror.counts.writes(), 0);
    assert!(b.mirror.counts.reads() > 0);
}

#[tokio::test]
async fn header_wrapper_passes_answers_through_without_writing() {
    let header = BlockHeader {
        merkle_root: [1; 32],
        block_hash: [2; 32],
    };
    let script = ScriptedHeaders::new()
        .script(5, Ok(Some(header)))
        .script(6, Err(AppError::Store("db down".into())));
    let counted = Counting::new(script);
    let read = ReadHeaders(&counted);
    assert_eq!(read.header(5).await, Ok(Some(header)));
    assert_eq!(read.header(7).await, Ok(None));
    assert_eq!(read.header(6).await, Err(AppError::Store("db down".into())));
    assert_eq!(counted.counts.writes(), 0);
    assert_eq!(counted.counts.reads(), 3);
}

#[test]
fn verify_error_has_fixed_texts_and_wraps_port_errors() {
    let port = VerifyError::from(AppError::UnknownLedger);
    assert_eq!(port, VerifyError::Port(AppError::UnknownLedger));
    assert_eq!(port.to_string(), "verification read failed: unknown ledger");
    assert_eq!(
        VerifyError::BadClock.to_string(),
        "verification clock is not a UTC timestamp"
    );
    let _: &dyn std::error::Error = &VerifyError::BadClock;
}
