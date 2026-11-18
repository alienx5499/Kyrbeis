//! Each read port of the verification service fails on its own: error, no report.
//! proves H8.4, V-REP.4
use crate::support::anchors::{HEIGHT, confirmed};
use crate::support::build::{Built, build};
use crate::support::headers::{FixedClock, ScriptedHeaders};
use kyrbeis_anchoring::app::mirror::MirrorEntry;
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionRecord, RevisionSeq};
use kyrbeis_ledger::{AppError, DigestStore};
use kyrbeis_verification::app::{
    AnchorRead, DigestRead, HeaderRead, JournalRead, MirrorRead, ReadAnchors, ReadDigests,
    ReadHeaders, ReadJournal, ReadMirror, VerifyError, verify_ledger,
};
use kyrbeis_verification::domain::VerifyConfig;

const NOW: &str = "2026-01-01T01:00:00Z";

/// A port that always fails with a store error that is not a header failure.
struct Boom;
fn boom<T>() -> Result<T, AppError> {
    Err(AppError::Store("db down".into()))
}
impl JournalRead for Boom {
    async fn revisions(
        &self,
        _: &LedgerId,
    ) -> Result<(Vec<RevisionRecord>, Vec<RevisionSeq>), AppError> {
        boom()
    }
}
impl DigestRead for Boom {
    async fn digests(&self, _: &LedgerId) -> Result<Vec<(DigestId, Digest)>, AppError> {
        boom()
    }
}
impl AnchorRead for Boom {
    async fn anchor(&self, _: &DigestId) -> Result<Option<Anchor>, AppError> {
        boom()
    }
}
impl MirrorRead for Boom {
    async fn entries(&self, _: &LedgerId) -> Result<Vec<MirrorEntry>, AppError> {
        boom()
    }
}
impl HeaderRead for Boom {
    async fn header(&self, _: u64) -> Result<Option<BlockHeader>, AppError> {
        boom()
    }
}

/// Replaces the stored anchor with a confirmed one, so the header port is read.
async fn confirm(b: &Built) {
    let digest = b
        .digests
        .inner
        .get(&b.ledger, &b.digest_id)
        .await
        .unwrap()
        .unwrap();
    let mut proof = kyrbeis_ots::parse::parse(&crate::support::anchors::proof_bytes()).unwrap();
    proof.digest = digest.root;
    let bytes = kyrbeis_ots::serialize::serialize(&proof);
    let old = b.anchors.inner.get(&b.digest_id).await.unwrap().unwrap();
    let new = Anchor {
        version: old.version + 1,
        state: confirmed(HEIGHT, bytes),
        ..old.clone()
    };
    b.anchors.inner.save(&new, Some(old.version)).await.unwrap();
}

#[tokio::test]
async fn app_service_each_read_port_failure_returns_error_and_no_report() {
    let b = build().await;
    confirm(&b).await;
    let (j, d, a, m) = (
        ReadJournal(&b.journal),
        ReadDigests(&b.digests),
        ReadAnchors(&b.anchors),
        ReadMirror(&b.mirror),
    );
    let h = ReadHeaders(&ScriptedHeaders::new());
    let (clock, cfg) = (FixedClock(NOW.into()), VerifyConfig::default());
    let want = Err(VerifyError::Port(AppError::Store("db down".into())));
    let ok = verify_ledger(&j, &d, &a, &m, &h, &clock, &b.ledger, &cfg).await;
    assert!(
        ok.is_ok(),
        "control run with healthy ports must give a report"
    );
    let r = verify_ledger(&Boom, &d, &a, &m, &h, &clock, &b.ledger, &cfg).await;
    assert_eq!(r, want, "journal port");
    let r = verify_ledger(&j, &Boom, &a, &m, &h, &clock, &b.ledger, &cfg).await;
    assert_eq!(r, want, "digest port");
    let r = verify_ledger(&j, &d, &Boom, &m, &h, &clock, &b.ledger, &cfg).await;
    assert_eq!(r, want, "anchor port");
    let r = verify_ledger(&j, &d, &a, &Boom, &h, &clock, &b.ledger, &cfg).await;
    assert_eq!(r, want, "mirror port");
    let r = verify_ledger(&j, &d, &a, &m, &Boom, &clock, &b.ledger, &cfg).await;
    assert_eq!(r, want, "header port");
}
