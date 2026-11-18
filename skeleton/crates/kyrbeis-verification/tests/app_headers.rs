//! Header outcome mapping, port failures, bad clock and V1 for `verify_ledger`.
//! proves V3.1, V3.2, V3.3, V3.4, V-REP.4, V1.1, V1.2, V-TST.3

use crate::support::anchors::{HEIGHT, confirmed};
use crate::support::build::{Built, build};
use crate::support::counting::Counting;
use crate::support::headers::{FixedClock, ScriptedHeaders};
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_btc_headers::error::HeaderError;
use kyrbeis_ledger::{AppError, DigestStore};
use kyrbeis_verification::app::{
    ReadAnchors, ReadDigests, ReadHeaders, ReadJournal, ReadMirror, VerifyError, collect_inputs,
    verify_ledger,
};
use kyrbeis_verification::domain::{HeaderOutcome, IncompleteReason, VerifyConfig};

const NOW: &str = "2026-01-01T01:00:00Z";

/// Replaces the stored anchor with a confirmed one whose proof stamps the digest root.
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

async fn run(
    b: &Built,
    h: &Counting<ScriptedHeaders>,
    now: &str,
) -> Result<kyrbeis_verification::domain::Report, VerifyError> {
    verify_ledger(
        &ReadJournal(&b.journal),
        &ReadDigests(&b.digests),
        &ReadAnchors(&b.anchors),
        &ReadMirror(&b.mirror),
        &ReadHeaders(h),
        &FixedClock(now.to_string()),
        &b.ledger,
        &VerifyConfig::default(),
    )
    .await
}

fn script(answer: Result<Option<BlockHeader>, AppError>) -> Counting<ScriptedHeaders> {
    Counting::new(ScriptedHeaders::new().script(HEIGHT, answer))
}

async fn outcome_of(
    answer: Result<Option<BlockHeader>, AppError>,
) -> Result<HeaderOutcome, VerifyError> {
    let b = build().await;
    confirm(&b).await;
    let h = script(answer);
    let i = collect_inputs(
        &ReadJournal(&b.journal),
        &ReadDigests(&b.digests),
        &ReadAnchors(&b.anchors),
        &ReadMirror(&b.mirror),
        &ReadHeaders(&h),
        &FixedClock(NOW.to_string()),
        &b.ledger,
    )
    .await?;
    Ok(i.headers[&HEIGHT].clone())
}

// proves T7.2, T7.3
#[tokio::test]
async fn header_disagreement_is_typed() {
    // The variant alone selects the outcome.
    let r = outcome_of(Err(AppError::HeaderDisagreement)).await;
    assert_eq!(r, Ok(HeaderOutcome::Disagree));
    let r = outcome_of(Err(AppError::HeaderUnavailable)).await;
    assert_eq!(r, Ok(HeaderOutcome::Unavailable));
    // Two different texts, neither a typed variant: the text is never read, so
    // both are port errors and neither is a disagreement.
    for text in ["header disagreement", "sources differ"] {
        let r = outcome_of(Err(AppError::Store(text.into()))).await;
        assert_eq!(r, Err(VerifyError::Port(AppError::Store(text.into()))));
    }
    // The headers crate hands over the variant, not text.
    assert_eq!(
        AppError::from(HeaderError::Disagreement),
        AppError::HeaderDisagreement
    );
}

#[tokio::test]
async fn header_answers_map_to_outcomes() {
    let found = BlockHeader {
        merkle_root: [1; 32],
        block_hash: [2; 32],
    };
    assert_eq!(
        outcome_of(Ok(Some(found))).await,
        Ok(HeaderOutcome::Found(found))
    );
    assert_eq!(outcome_of(Ok(None)).await, Ok(HeaderOutcome::NotFound));
    let disagree = Err(HeaderError::Disagreement.into());
    assert_eq!(outcome_of(disagree).await, Ok(HeaderOutcome::Disagree));
    for e in [
        HeaderError::SourceFailed,
        HeaderError::Timeout,
        HeaderError::BadPow,
    ] {
        let r = outcome_of(Err(e.into())).await;
        assert_eq!(r, Ok(HeaderOutcome::Unavailable), "{e:?}");
    }
}

#[tokio::test]
async fn other_store_error_is_a_port_error_not_an_outcome() {
    let r = outcome_of(Err(AppError::Store("db down".into()))).await;
    assert_eq!(r, Err(VerifyError::Port(AppError::Store("db down".into()))));
}

#[tokio::test]
async fn incomplete_header_checks_leave_report_incomplete_without_findings() {
    let cases = [
        (Ok(None), IncompleteReason::HeaderNotFound),
        (
            Err(HeaderError::Disagreement.into()),
            IncompleteReason::HeadersDisagree,
        ),
        (
            Err(HeaderError::SourceFailed.into()),
            IncompleteReason::HeadersUnavailable,
        ),
    ];
    for (answer, reason) in cases {
        let b = build().await;
        confirm(&b).await;
        let report = run(&b, &script(answer), NOW).await.expect("report");
        assert!(report.clean(), "{reason:?}: {:?}", report.findings);
        assert!(!report.complete(), "{reason:?}");
        assert_eq!(report.incomplete.len(), 1);
        assert_eq!(report.incomplete[0].reason, reason);
        assert_eq!(report.incomplete[0].bitcoin_height, HEIGHT);
    }
}

#[tokio::test]
async fn port_failure_returns_error_and_no_report() {
    let b = build().await;
    confirm(&b).await;
    let r = run(&b, &script(Err(AppError::Store("db down".into()))), NOW).await;
    assert_eq!(r, Err(VerifyError::Port(AppError::Store("db down".into()))));
}

#[tokio::test]
async fn bad_clock_gives_bad_clock_error() {
    let b = build().await;
    let r = run(&b, &script(Ok(None)), "yesterday").await;
    assert_eq!(r, Err(VerifyError::BadClock));
}

#[tokio::test]
async fn one_header_fetch_per_distinct_confirmed_height() {
    let b = build().await;
    confirm(&b).await;
    // A second digest id known only to the mirror, confirmed at the same height.
    let first = b.anchors.inner.get(&b.digest_id).await.unwrap().unwrap();
    let id = kyrbeis_ledger::domain::journal::DigestId::new("mirror-only".to_string());
    let second = Anchor {
        digest_id: id.clone(),
        version: 0,
        ..first.clone()
    };
    b.anchors.inner.save(&second, None).await.unwrap();
    let digest = b
        .digests
        .inner
        .get(&b.ledger, &b.digest_id)
        .await
        .unwrap()
        .unwrap();
    let entry = MirrorEntry {
        ledger: b.ledger.clone(),
        digest_id: id,
        tree_size: digest.tree_size + 1,
        root: digest.root,
        issued_at: digest.issued_at.clone(),
        ots: None,
    };
    b.mirror.inner.publish(&entry).await.unwrap();
    let h = script(Ok(None));
    run(&b, &h, NOW).await.expect("report");
    assert_eq!(h.counts.reads(), 1);
    assert_eq!(h.counts.writes(), 0);
}

#[tokio::test]
async fn full_run_writes_nothing_and_reads_everything() {
    let b = build().await;
    confirm(&b).await;
    let h = script(Ok(None));
    let (j, d, a, m) = (
        &b.journal.counts,
        &b.digests.counts,
        &b.anchors.counts,
        &b.mirror.counts,
    );
    let before = [j.writes(), d.writes(), a.writes(), m.writes()];
    run(&b, &h, NOW).await.expect("report");
    assert_eq!(
        [
            j.writes(),
            d.writes(),
            a.writes(),
            m.writes(),
            h.counts.writes()
        ],
        [before[0], before[1], before[2], before[3], 0]
    );
    for c in [j, d, a, m, &h.counts] {
        assert!(c.reads() > 0);
    }
}
