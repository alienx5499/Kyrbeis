//! The `seed` command (requirements I12.2, I12.3, I12.4, I15.6).
//!
//! API these tests fix for task 10.2 (design: "Seed (I12)"):
//!
//! ```text
//! app::seed::seed(port: &impl Port, ledger_id: Option<&str>) -> Result<(), SeedError>
//! app::seed::SeedError  { LedgerIdMissing, App(AppError) }   Display of LedgerIdMissing names
//!                       `business create`; `None` and `Some("")` both mean missing, and
//!                       nothing is sent to the Port in that case.
//! app::seed_data::{DEMO_DATE, EDIT_NUMBER, CANCEL_NUMBER, CREDIT_NOTE_NUMBER}: &str
//!     DEMO_DATE is any date inside the one demo Financial_Year; the three numbers name the
//!     invoice that is edited, the invoice that is cancelled and the credit note.
//! ```
//!
//! Requests: read the index once. Credit note number listed => stop (1 read, 0 writes).
//! Index absent => phase 1 (ONE commit: all invoices + index), then read the edit target and
//! the cancel target, then phase 2 (ONE commit: edit, cancel, credit note, index).
//! Only phase 1 present => skip phase 1, read the two targets, run phase 2.
//! Each committed phase is followed by one digest request, so a fresh seed leaves two digests.
use invoices::adapters::document::index_from_value;
use invoices::app::error::AppError;
use invoices::app::port::{DigestOutcome, Port, PortError};
use invoices::app::seed::{SeedError, seed};
use invoices::app::seed_data::{CANCEL_NUMBER, CREDIT_NOTE_NUMBER, DEMO_DATE, EDIT_NUMBER};
use invoices::domain::index::{Index, IndexEntry};

use crate::support::fixtures::{assert_nothing_written, delta, index_of, ready};
use crate::support::flaky::FlakyCommit;
use crate::support::spy::Spy;

const LEDGER: &str = "00000000-0000-4000-8000-000000000001";

async fn index_of_demo(spy: &Spy) -> Index {
    let stored = spy
        .read("index", &index_of(DEMO_DATE))
        .await
        .expect("read")
        .expect("index");
    index_from_value(&stored.data).expect("index body")
}

fn entry<'a>(index: &'a Index, number: &str) -> &'a IndexEntry {
    index
        .entries()
        .iter()
        .find(|e| e.number == number)
        .expect("listed")
}

#[tokio::test]
async fn seed_twice_writes_nothing_new() {
    // proves I12.3 and I15.6: the rerun is one read and no write.
    let spy = ready().await;
    seed(&spy, Some(LEDGER)).await.expect("first seed");
    let (before, journal, blocks) = (spy.calls(), spy.inner.journal_len(), spy.blocks().len());
    seed(&spy, Some(LEDGER)).await.expect("second seed");
    assert_eq!(delta(spy.calls(), before), (1, 1, 0), "one read, no commit");
    assert_nothing_written(&spy, before, journal);
    assert_eq!(spy.blocks().len(), blocks);
}

#[tokio::test]
async fn missing_ledger_id_writes_nothing_and_sends_no_request() {
    // proves I12.4: the message tells the operator to run `business create` first.
    for id in [None, Some("")] {
        let spy = Spy::default();
        let err = seed(&spy, id).await.expect_err("must fail");
        assert_eq!(err, SeedError::LedgerIdMissing);
        assert!(
            err.to_string().contains("business create"),
            "message: {err}"
        );
        assert_eq!(spy.calls().total(), 0, "no request of any kind");
        assert_eq!(spy.inner.journal_len(), 0);
        assert!(spy.blocks().is_empty());
    }
}

#[tokio::test]
async fn fresh_seed_request_counts_match_design() {
    // proves I15.6: 1 read, 1 block, 2 reads, 1 block.
    let spy = ready().await;
    let before = spy.calls();
    seed(&spy, Some(LEDGER)).await.expect("seed");
    assert_eq!(
        delta(spy.calls(), before),
        (7, 3, 2),
        "3 reads, 2 commits and 2 digest requests, nothing else"
    );
    let blocks = spy.blocks();
    assert_eq!(blocks.len(), 2);
    let last_table = |b: &Vec<invoices::app::port::Write>| b.last().expect("write").table.clone();
    assert_eq!(
        last_table(&blocks[0]),
        "index",
        "phase 1 updates the index in its block"
    );
    assert_eq!(
        last_table(&blocks[1]),
        "index",
        "phase 2 updates the index in its block"
    );
    assert!(blocks[0].len() >= 6, "five or more invoices plus the index");
    assert_eq!(blocks[0][0].expected_version, None, "invoices are created");
    assert_eq!(
        blocks[1].last().expect("index").expected_version,
        Some(0),
        "index from phase 1"
    );
}

#[tokio::test]
async fn fresh_seed_content_is_in_the_index_with_correct_status() {
    // proves I12.2: one business, one Financial_Year, an edit, a cancellation and a credit note.
    let spy = ready().await;
    seed(&spy, Some(LEDGER)).await.expect("seed");
    let index = index_of_demo(&spy).await;

    let plain = index
        .entries()
        .iter()
        .filter(|e| e.kind == "invoice")
        .count();
    let notes = index
        .entries()
        .iter()
        .filter(|e| e.kind == "credit_note")
        .count();
    assert!(plain >= 5, "a month of invoices, got {plain}");
    assert_eq!(notes, 1, "one credit note");
    assert_eq!(entry(&index, CREDIT_NOTE_NUMBER).kind, "credit_note");
    assert_eq!(entry(&index, CREDIT_NOTE_NUMBER).status, "issued");
    assert_eq!(entry(&index, CANCEL_NUMBER).status, "cancelled");
    assert_eq!(entry(&index, EDIT_NUMBER).status, "issued");
    let cancelled = index
        .entries()
        .iter()
        .filter(|e| e.status == "cancelled")
        .count();
    assert_eq!(cancelled, 1, "only the cancel target is cancelled");

    let mut gstins = std::collections::BTreeSet::new();
    for e in index.entries() {
        let doc = spy
            .read("invoices", &e.invoice_id)
            .await
            .expect("read")
            .expect("exists");
        gstins.insert(
            doc.data["seller"]["gstin"]
                .as_str()
                .expect("gstin")
                .to_owned(),
        );
        let revisions = spy
            .history("invoices", &e.invoice_id)
            .await
            .expect("history");
        let touched = e.number == EDIT_NUMBER || e.number == CANCEL_NUMBER;
        assert_eq!(
            revisions.len(),
            if touched { 2 } else { 1 },
            "revisions of {}",
            e.number
        );
        if touched {
            let meta = &revisions[1].canonical["meta"];
            assert!(!meta["reason"].as_str().expect("reason").trim().is_empty());
            assert!(!meta["actor"].as_str().expect("actor").trim().is_empty());
        }
    }
    assert_eq!(gstins.len(), 1, "one demo business: {gstins:?}");
    let original = entry(&index, EDIT_NUMBER);
    assert_ne!(original.total.0, 0, "the edited invoice still has a total");
}

#[tokio::test]
async fn resumes_from_phase_one_only() {
    // proves I12.2 and I15.6: phase 1 present, so read index, read the two targets, one commit.
    let fresh = ready().await;
    seed(&fresh, Some(LEDGER)).await.expect("seed");
    let want = index_of_demo(&fresh).await;

    let spy = ready().await;
    let err = seed(&FlakyCommit::new(&spy, 2), Some(LEDGER))
        .await
        .expect_err("phase 2 fails");
    assert_eq!(err, SeedError::App(AppError::Port(PortError::Unreachable)));
    assert_eq!(spy.blocks().len(), 1, "only phase 1 reached the ledger");
    assert_eq!(
        index_of_demo(&spy).await.entries().len(),
        want.entries().len() - 1
    );

    let before = spy.calls();
    seed(&spy, Some(LEDGER)).await.expect("resume");
    assert_eq!(
        delta(spy.calls(), before),
        (5, 3, 1),
        "3 reads, phase 2's one commit and its digest"
    );
    assert_eq!(spy.blocks().len(), 2);
    assert_eq!(
        index_of_demo(&spy).await,
        want,
        "same end state as a fresh seed"
    );
    assert_eq!(spy.inner.journal_len(), fresh.inner.journal_len());
}

#[tokio::test]
async fn each_phase_is_followed_by_its_own_digest() {
    // block 1, digest, block 2, digest: the first digest ends where block 1 ends.
    let spy = ready().await;
    let start = spy.inner.journal_len() as u64;
    seed(&spy, Some(LEDGER)).await.expect("seed");
    let blocks = spy.blocks();
    let digests = spy.digests().await.expect("digests");
    let sizes: Vec<u64> = digests.iter().map(|d| d.tree_size).collect();
    assert_eq!(
        sizes,
        vec![
            start + blocks[0].len() as u64,
            spy.inner.journal_len() as u64
        ],
        "one digest after each block"
    );
    seed(&spy, Some(LEDGER)).await.expect("rerun");
    assert_eq!(
        spy.digests().await.expect("digests").len(),
        2,
        "a rerun asks for no digest"
    );
}

#[tokio::test]
async fn a_digest_loop_that_already_covered_the_size_does_not_fail_seed() {
    let spy = ready().await;
    spy.digest_loop
        .store(true, std::sync::atomic::Ordering::SeqCst);
    seed(&spy, Some(LEDGER)).await.expect("seed succeeds");
    let digests = spy.digests().await.expect("digests");
    assert_eq!(digests.len(), 2, "one digest per size, from the loop");
    // The fake keeps the ledger's contract: a second digest at one size is reported, not stored.
    assert_eq!(spy.issue_digest().await, Ok(DigestOutcome::AlreadyCovered));
    assert_eq!(spy.digests().await.expect("digests").len(), 2);
}
