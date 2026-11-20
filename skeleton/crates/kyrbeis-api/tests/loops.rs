//! Loops (LOOP-1, LOOP-2, LOOP-3) driven by a fake clock; nothing sleeps.

use crate::support::failing::{FAIL, Flaky, PANIC, WORK};
use crate::support::synthetic::{HEIGHT, header, proof_for, receipts};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use kyrbeis_anchoring::app::memory::calendar::MemoryCalendar;
use kyrbeis_anchoring::app::mirror::Mirror;
use kyrbeis_api::backend::{Backend, LedgerReads, LoopPasses};
use kyrbeis_api::clock::{FakeLoopClock, LoopClock};
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::loops::due::due;
use kyrbeis_api::loops::runner::{
    ANCHOR_INTERVAL_SECS, DIGEST_INTERVAL_SECS, LoopState, PURGE_INTERVAL_SECS, StepOutcome,
    anchor_job, digest_job, purge_job, step,
};
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::requests::BlockRequest;
use kyrbeis_api::router::router;
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;

async fn ledger(b: &dyn Backend) -> LedgerId {
    let l = b.create_ledger("books".into()).await.expect("ledger");
    b.create_table(&l, "invoices".into()).await.expect("table");
    l
}

fn digest_at(
    b: &Arc<dyn Backend>,
    st: &mut LoopState,
    now: u64,
) -> impl std::future::Future<Output = StepOutcome> {
    step("digest", st, now, DIGEST_INTERVAL_SECS, || digest_job(b))
}

fn anchor_at(
    b: &Arc<dyn Backend>,
    st: &mut LoopState,
    now: u64,
) -> impl std::future::Future<Output = StepOutcome> {
    step("anchor", st, now, ANCHOR_INTERVAL_SECS, || anchor_job(b))
}

async fn put(b: &dyn Backend, l: &LedgerId, n: u32) {
    let id = uuid::Uuid::new_v4().to_string();
    let req: BlockRequest = serde_json::from_value(json!({"writes": [
        {"table": "invoices", "document_id": id, "op": "put", "data": {"n": n}, "actor": "tester", "reason": "r"}]}))
    .expect("request");
    b.commit_block(l, req).await.expect("commit");
}

#[test]
fn due_follows_the_interval() {
    // proves LOOP-1.1, LOOP-2.1
    assert!(due(None, 0, 3600));
    assert!(!due(Some(100), 3699, 3600));
    assert!(due(Some(100), 3700, 3600));
    assert!(
        !due(Some(500), 100, 60),
        "a clock that went back is not due"
    );
}

#[tokio::test]
async fn hourly_digest_loop_issues_one_digest_per_ledger_with_new_revisions() {
    // proves LOOP-1.1
    let b: Arc<dyn Backend> = Arc::new(MemoryWiring::new());
    let clock = FakeLoopClock::new(1_000);
    let (a, c) = (ledger(&*b).await, ledger(&*b).await);
    put(&*b, &a, 1).await;
    put(&*b, &c, 1).await;
    let mut st = LoopState::default();
    let first = digest_at(&b, &mut st, clock.now_secs()).await;
    assert_eq!(first, StepOutcome::Done);
    assert_eq!(b.list_digests(&a).await.unwrap().len(), 1);
    assert_eq!(b.list_digests(&c).await.unwrap().len(), 1);
    put(&*b, &a, 2).await;
    clock.advance(DIGEST_INTERVAL_SECS - 1);
    let early = digest_at(&b, &mut st, clock.now_secs()).await;
    assert_eq!(early, StepOutcome::NotDue);
    assert_eq!(b.list_digests(&a).await.unwrap().len(), 1);
    clock.advance(1);
    let hourly = digest_at(&b, &mut st, clock.now_secs()).await;
    assert_eq!(hourly, StepOutcome::Done);
    assert_eq!(b.list_digests(&a).await.unwrap().len(), 2);
    assert_eq!(
        b.list_digests(&c).await.unwrap().len(),
        1,
        "no new revisions, no digest"
    );
}

#[tokio::test]
async fn idle_ledger_gets_no_digest() {
    // proves LOOP-1.2
    let w = MemoryWiring::new();
    let empty = ledger(&w).await;
    let busy = ledger(&w).await;
    put(&w, &busy, 1).await;
    assert_eq!(w.digest_pass().await.unwrap().len(), 1);
    assert!(w.list_digests(&empty).await.unwrap().is_empty());
    assert!(
        w.digest_pass().await.unwrap().is_empty(),
        "second pass without writes"
    );
    assert_eq!(w.list_digests(&busy).await.unwrap().len(), 1);
}

#[tokio::test]
async fn anchor_loop_publishes_digest_then_adds_proof_on_confirm() {
    // proves LOOP-2.1, LOOP-2.2, LOOP-2.3, LOOP-2.4
    // Same operations on two wirings give the same root (ids and clock are counters),
    // so the first run tells the calendar which proof to serve.
    let seed = MemoryWiring::new();
    let (l, _, digest) = one_digest(&seed).await;
    let (bytes, merkle) = proof_for(digest.root);
    let calendar = MemoryCalendar::new(receipts(), Some(bytes.clone()));
    let w = Arc::new(MemoryWiring::with_calendar(calendar));
    let (l2, id2, digest2) = one_digest(&*w).await;
    assert_eq!((&l, &digest), (&l2, &digest2));
    let (l, id2, digest) = (l2, id2, digest2);
    w.outbox.push(&l, &id2, &digest);
    let b: Arc<dyn Backend> = w.clone();
    let mut st = LoopState::default();

    let out = anchor_at(&b, &mut st, 0).await;
    assert_eq!(out, StepOutcome::Done);
    let entries = w.mirror.entries(&l).await.unwrap();
    assert_eq!(entries.len(), 1, "digest published");
    assert_eq!(entries[0].digest_id, id2);
    assert_eq!(entries[0].root, digest.root);
    assert!(entries[0].ots.is_none(), "no proof before confirmation");

    let early = anchor_at(&b, &mut st, ANCHOR_INTERVAL_SECS - 1).await;
    assert_eq!(early, StepOutcome::NotDue);

    w.headers.set(HEIGHT, header(merkle));
    let out = anchor_at(&b, &mut st, ANCHOR_INTERVAL_SECS).await;
    assert_eq!(out, StepOutcome::Done);
    let entries = w.mirror.entries(&l).await.unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0].ots.as_deref(),
        Some(bytes.as_slice()),
        "proof added on confirm"
    );

    // A restart (more passes) changes nothing.
    for n in 2..5 {
        let t = n * ANCHOR_INTERVAL_SECS;
        assert_eq!(
            step("anchor", &mut st, t, ANCHOR_INTERVAL_SECS, || anchor_job(
                &b
            ))
            .await,
            StepOutcome::Done
        );
    }
    assert_eq!(w.mirror.entries(&l).await.unwrap(), entries);
}

async fn one_digest(b: &dyn Backend) -> (LedgerId, DigestId, Digest) {
    let l = ledger(b).await;
    let req: BlockRequest = serde_json::from_value(json!({"writes": [
        {"table": "invoices", "document_id": "00000000-0000-4000-8000-000000000001", "op": "put",
         "data": {"n": 1}, "actor": "tester", "reason": "r"}]}))
    .expect("request");
    b.commit_block(&l, req).await.expect("commit");
    let id = b.issue_digest(&l).await.expect("digest");
    let digest = b.list_digests(&l).await.expect("list").remove(0).1;
    (l, id, digest)
}

#[tokio::test]
async fn loop_error_does_not_stop_server() {
    // proves LOOP-3.1, LOOP-3.2
    let flaky = Arc::new(Flaky::new());
    let b: Arc<dyn Backend> = flaky.clone();
    let app = router(b.clone(), &HttpConfig::default());
    let mut st = LoopState::default();

    let failed = digest_at(&b, &mut st, 0).await;
    assert_eq!(failed, StepOutcome::Failed);
    assert_eq!(st.last, Some(0), "the schedule advances after an error");
    flaky.set(PANIC);
    let t = DIGEST_INTERVAL_SECS;
    let panicked = digest_at(&b, &mut st, t).await;
    assert_eq!(panicked, StepOutcome::Panicked);
    let anchor_panic = step("anchor", &mut LoopState::default(), 0, 60, || {
        anchor_job(&b)
    })
    .await;
    assert_eq!(anchor_panic, StepOutcome::Panicked);

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK, "HTTP still serves");

    flaky.set(WORK);
    let again = digest_at(&b, &mut st, 2 * DIGEST_INTERVAL_SECS).await;
    assert_eq!(
        again,
        StepOutcome::Done,
        "the next interval runs the loop again"
    );

    // proves S7.4: the purge job fails, panics and advances like the others.
    let mut purge = LoopState::default();
    flaky.set(FAIL);
    assert_eq!(
        step("purge", &mut purge, 0, PURGE_INTERVAL_SECS, || purge_job(
            &b
        ))
        .await,
        StepOutcome::Failed
    );
    assert_eq!(purge.last, Some(0));
    flaky.set(PANIC);
    let t = PURGE_INTERVAL_SECS;
    assert_eq!(
        step("purge", &mut purge, t, PURGE_INTERVAL_SECS, || purge_job(
            &b
        ))
        .await,
        StepOutcome::Panicked
    );
    assert_eq!(purge.last, Some(t));
    flaky.set(WORK);
    let next = 2 * PURGE_INTERVAL_SECS;
    assert_eq!(
        step(
            "purge",
            &mut purge,
            next,
            PURGE_INTERVAL_SECS,
            || purge_job(&b)
        )
        .await,
        StepOutcome::Done
    );
}

#[test]
fn background_loops_let_an_idle_database_sleep() {
    // Neon suspends a compute after 5 idle minutes; loops that touch the
    // database must run less often than that, or it never sleeps.
    assert_eq!(DIGEST_INTERVAL_SECS, 3600);
    assert_eq!(ANCHOR_INTERVAL_SECS, 900);
    assert_eq!(
        PURGE_INTERVAL_SECS,
        kyrbeis_sandbox::domain::notice::PURGE_INTERVAL_SECS
    );
}
