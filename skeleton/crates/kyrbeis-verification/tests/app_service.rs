//! Read wrappers: each reads through its store and never writes.
//! proves V1.1, V1.2, V-LAY.3
use crate::support::build::build;
use crate::support::counting::Counting;
use crate::support::headers::FixedClock;
use crate::support::headers::ScriptedHeaders;
use kyrbeis_anchoring::app::mirror::MirrorEntry;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionRecord, RevisionSeq};
use kyrbeis_verification::app::{
    AnchorRead, DigestRead, HeaderRead, JournalRead, MirrorRead, ReadAnchors, ReadDigests,
    ReadHeaders, ReadJournal, ReadMirror, VerifyError, collect_inputs,
};
use std::cell::RefCell;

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
    let unknown = DigestId::new("unknown".to_string());
    let found = ReadAnchors(&b.anchors)
        .anchors(&[b.digest_id.clone(), unknown])
        .await
        .expect("read");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].digest_id, b.digest_id);
    assert_eq!(b.anchors.counts.writes(), 0);
    assert_eq!(b.anchors.counts.reads(), 1, "one store read for every id");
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

/// Three digests and nothing else; anchor reads are recorded.
#[derive(Default)]
struct ThreeDigests {
    anchor_calls: RefCell<Vec<Vec<DigestId>>>,
}
impl JournalRead for ThreeDigests {
    async fn revisions(
        &self,
        _: &LedgerId,
    ) -> Result<(Vec<RevisionRecord>, Vec<RevisionSeq>), AppError> {
        Ok((Vec::new(), Vec::new()))
    }
}
impl DigestRead for ThreeDigests {
    async fn digests(&self, _: &LedgerId) -> Result<Vec<(DigestId, Digest)>, AppError> {
        Ok((1..=3)
            .map(|n| {
                let d = Digest {
                    tip_seq: RevisionSeq(n - 1),
                    tree_size: n,
                    root: [0; 32],
                    issued_at: "2026-01-01T00:00:00Z".into(),
                };
                (DigestId::new(format!("d{n}")), d)
            })
            .collect())
    }
}
impl AnchorRead for ThreeDigests {
    async fn anchors(&self, ids: &[DigestId]) -> Result<Vec<Anchor>, AppError> {
        self.anchor_calls.borrow_mut().push(ids.to_vec());
        Ok(Vec::new())
    }
}
impl MirrorRead for ThreeDigests {
    async fn entries(&self, _: &LedgerId) -> Result<Vec<MirrorEntry>, AppError> {
        Ok(Vec::new())
    }
}
impl HeaderRead for ThreeDigests {
    async fn header(&self, _: u64) -> Result<Option<BlockHeader>, AppError> {
        Ok(None)
    }
}

// proves V1.1: anchors of every digest come from one read, and a digest with
// no anchor is kept as `None`.
#[tokio::test]
async fn collect_reads_all_anchors_in_one_call() {
    let p = ThreeDigests::default();
    let clock = FixedClock("2026-01-01T01:00:00Z".into());
    let ledger = LedgerId::new("l".to_string());
    let inputs = collect_inputs(&p, &p, &p, &p, &p, &clock, &ledger)
        .await
        .expect("collect");
    let calls = p.anchor_calls.borrow();
    assert_eq!(calls.len(), 1, "one anchor read for all digests");
    let want: Vec<DigestId> = (1..=3).map(|n| DigestId::new(format!("d{n}"))).collect();
    assert_eq!(calls[0], want);
    assert_eq!(inputs.anchors.len(), 3);
    assert!(inputs.anchors.values().all(Option::is_none));
}
