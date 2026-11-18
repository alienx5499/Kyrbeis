//! Request counts, cancelled originals, credit notes and editor/reason on writes
//! (requirements I3.3, I5.1, I8.2, I15.6, property I3). Second half of `changes_app`.
use invoices::adapters::document::index_from_value;
use invoices::app::cancel::cancel_invoice;
use invoices::app::credit_note::issue_credit_note;
use invoices::app::edit::edit_invoice;
use invoices::app::error::AppError;
use invoices::app::port::Port;
use invoices::domain::error::DomainError;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::fixtures::{
    assert_nothing_written, date_of, delta, id_of, input, number_of, ready, seller,
};
use crate::support::issued::issued;

const DATE: &str = "2025-06-15";

#[tokio::test]
async fn request_counts_match_design() {
    // proves I15.6: issue 3, edit 3, cancel 3, credit note 4 requests.
    let spy = ready().await;
    let before = spy.calls();
    let a = issued(&spy, "INV/001").await;
    let b = issued(&spy, "INV/002").await;
    assert_eq!(
        delta(spy.calls(), before),
        (6, 4, 2),
        "issue: 2 reads + 1 commit each"
    );

    let before = spy.calls();
    edit_invoice(&spy, &a, input("INV/001", DATE, 4), "fix", "ca")
        .await
        .expect("edit");
    assert_eq!(
        delta(spy.calls(), before),
        (3, 2, 1),
        "edit: GET invoice, GET index, POST"
    );

    let before = spy.calls();
    cancel_invoice(&spy, &b, "void", "ca")
        .await
        .expect("cancel");
    assert_eq!(
        delta(spy.calls(), before),
        (3, 2, 1),
        "cancel: GET invoice, GET index, POST"
    );

    let before = spy.calls();
    issue_credit_note(&spy, &a, number_of("CN/001"), date_of("2026-04-02"))
        .await
        .expect("note");
    assert_eq!(
        delta(spy.calls(), before),
        (4, 3, 1),
        "credit note: 3 GET + POST"
    );
    let block = spy.blocks().last().cloned().expect("block");
    assert_eq!(block.len(), 2, "note and index in one block");
    assert_eq!(
        block[1].expected_version, None,
        "next year's index is created"
    );
}

#[tokio::test]
async fn cancelled_invoice_rejected_by_edit_and_cancel() {
    // proves I5.1: a cancelled invoice cannot be edited or cancelled; nothing is written.
    let spy = ready().await;
    let id = issued(&spy, "INV/001").await;
    cancel_invoice(&spy, &id, "void", "ca")
        .await
        .expect("cancel");
    let (before, journal) = (spy.calls(), spy.inner.journal_len());
    let err = edit_invoice(&spy, &id, input("INV/001", DATE, 5), "again", "ca").await;
    assert_eq!(err, Err(AppError::Domain(DomainError::AlreadyCancelled)));
    let err = cancel_invoice(&spy, &id, "again", "ca").await;
    assert_eq!(err, Err(AppError::Domain(DomainError::AlreadyCancelled)));
    assert_nothing_written(&spy, before, journal);
}

#[tokio::test]
async fn credit_note_of_cancelled_original_rejected() {
    // proves I5.1: OriginalCancelled, nothing written.
    let spy = ready().await;
    let id = issued(&spy, "INV/001").await;
    cancel_invoice(&spy, &id, "void", "ca")
        .await
        .expect("cancel");
    let (before, journal) = (spy.calls(), spy.inner.journal_len());
    let err = issue_credit_note(&spy, &id, number_of("CN/001"), date_of(DATE)).await;
    assert_eq!(err, Err(AppError::Domain(DomainError::OriginalCancelled)));
    assert_nothing_written(&spy, before, journal);
}

#[tokio::test]
async fn credit_note_writes_negative_invoice_naming_the_original() {
    // proves I5.1 (credit note path) and I8.2: the note is a new document, created, with an index entry.
    let spy = ready().await;
    let id = issued(&spy, "INV/001").await;
    let note = issue_credit_note(&spy, &id, number_of("CN/001"), date_of("2025-07-01"))
        .await
        .expect("note");
    assert_eq!(note.0, id_of("CN/001", "2025-07-01"));
    let block = spy.blocks().last().cloned().expect("block");
    assert_eq!(block[0].table, "invoices");
    assert_eq!(block[0].document_id, note.0);
    assert_eq!(
        block[0].expected_version, None,
        "created, never overwritten"
    );
    assert_eq!(
        (block[0].actor.as_str(), block[1].actor.as_str()),
        ("invoice-trail", "invoice-trail")
    );
    let data = &block[0].data;
    assert_eq!(data["kind"], "credit_note");
    assert_eq!(data["credit_note_of"], "INV/001");
    assert_eq!(data["number"], "CN/001");
    // 3 x 1000.00 at 18% = 3000.00 taxable, 540.00 tax, 3540.00 total, negated as paisa strings.
    assert_eq!(data["totals"]["taxable"], "-300000");
    assert_eq!(data["totals"]["total"], "-354000");
    assert_eq!(data["lines"][0]["taxable"], "-300000");
    let index = index_from_value(&block[1].data).expect("index");
    assert_eq!(index.entries().len(), 2);
    assert_eq!(index.entries()[1].kind, "credit_note");
    assert_eq!(block[1].expected_version, Some(0));
    let original = spy
        .read("invoices", &id.0)
        .await
        .expect("read")
        .expect("exists");
    assert_eq!(original.version, 0, "the original is untouched");
    assert_eq!(seller().as_str(), data["seller"]["gstin"]);
}

#[tokio::test]
async fn edit_and_cancel_writes_carry_editor_and_reason() {
    // proves I3.3: actor = editor and reason in both writes of the block, and the index follows.
    let spy = ready().await;
    let id = issued(&spy, "INV/001").await;
    edit_invoice(&spy, &id, input("INV/001", DATE, 4), "wrong qty", "ca-asha")
        .await
        .expect("edit");
    let block = spy.blocks().last().cloned().expect("block");
    for w in &block {
        assert_eq!(
            (w.actor.as_str(), w.reason.as_str()),
            ("ca-asha", "wrong qty")
        );
    }
    assert_eq!(block[0].data["lines"][0]["quantity"], json!(4));
    let index = index_from_value(&block[1].data).expect("index");
    assert_eq!(
        index.entries()[0].total.0,
        472_000,
        "index entry shows the edited total"
    );

    cancel_invoice(&spy, &id, "duplicate", "ca-asha")
        .await
        .expect("cancel");
    let block = spy.blocks().last().cloned().expect("block");
    for w in &block {
        assert_eq!(
            (w.actor.as_str(), w.reason.as_str()),
            ("ca-asha", "duplicate")
        );
    }
    assert_eq!(block[0].data["status"], Value::from("cancelled"));
    let index = index_from_value(&block[1].data).expect("index");
    assert_eq!(index.entries()[0].status, "cancelled");
    assert_eq!(index.entries().len(), 1, "the entry is replaced, not added");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    // Feature: invoice-trail, Property 6: Blank reasons write nothing
    // proves I3
    #[test]
    fn blank_reasons_write_nothing(reason in "[ \\t\\n\\r]{0,12}", editor in "[a-z]{1,8}") {
        let rt = tokio::runtime::Builder::new_current_thread().build().expect("runtime");
        rt.block_on(async {
            let spy = ready().await;
            let id = issued(&spy, "INV/001").await;
            let (before, journal) = (spy.calls(), spy.inner.journal_len());
            let edit = edit_invoice(&spy, &id, input("INV/001", DATE, 5), &reason, &editor).await;
            let cancel = cancel_invoice(&spy, &id, &reason, &editor).await;
            assert_eq!(edit, Err(AppError::Domain(DomainError::BlankReason)));
            assert_eq!(cancel, Err(AppError::Domain(DomainError::BlankReason)));
            assert_nothing_written(&spy, before, journal);
        });
    }
}
