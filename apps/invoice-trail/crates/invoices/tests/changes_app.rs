//! Edit, cancel and credit-note commands (requirements I3.1, I3.3, I5.1, I8.3, I8.4, I15.6).
//!
//! API these tests fix for task 8.4 (design: "Command flows and request counts", "Error Handling"):
//!
//! ```text
//! app::edit::edit_invoice(port: &impl Port, target: &InvoiceId, input: InvoiceInput,
//!                         reason: &str, editor: &str) -> Result<InvoiceId, AppError>
//! app::cancel::cancel_invoice(port: &impl Port, target: &InvoiceId,
//!                             reason: &str, editor: &str) -> Result<InvoiceId, AppError>
//! app::credit_note::issue_credit_note(port: &impl Port, original: &InvoiceId,
//!                                     number: InvoiceNumber, date: InvoiceDate)
//!                                     -> Result<InvoiceId, AppError>
//!     (InvoiceId is app::issue::InvoiceId; actor of a credit note is the fixed `invoice-trail`)
//! ```
//!
//! edit / cancel, 3 requests, in this order, each document read once:
//!   1. Change::new(reason, editor)   BlankReason / BlankEditor -> AppError::Domain, nothing written
//!   2. read("invoices", target)      None -> NotFound; the stored `version` is the expected_version
//!   3. domain edit / cancel          AlreadyCancelled / NumberChanged -> AppError::Domain
//!   4. read("index", index_id(stored invoice's Financial_Year)); replace the entry (entry_of)
//!   5. ONE commit of two Writes, invoice first then index, both with actor = editor, reason = reason,
//!      expected_version = Some(version just read). A stale version gives AppError::Port(Conflict).
//!
//! credit note, 4 requests: read original (NotFound if absent), build the note (OriginalCancelled ->
//! AppError::Domain), read the new number (must be None, else DuplicateNumber), read the index of the
//! note's Financial_Year (None = new index), ONE commit: the note (create, expected_version None) and
//! the index. Both writes carry actor `invoice-trail` and reason `credit note`.
use invoices::app::cancel::cancel_invoice;
use invoices::app::edit::edit_invoice;
use invoices::app::error::AppError;
use invoices::app::issue::issue_invoice;
use invoices::app::port::PortError;
use invoices::domain::error::DomainError;

use crate::support::fixtures::{
    assert_nothing_written, bump, id_of, index_of, input, ready, stored_version,
};
use crate::support::issued::issued;
use crate::support::racing::Racing;

const DATE: &str = "2025-06-15";

#[tokio::test]
async fn edit_without_reason_rejected() {
    // proves I3.1: no reason, no write.
    let spy = ready().await;
    let id = issued(&spy, "INV/001").await;
    for reason in ["", "   ", "\t\n"] {
        let (before, journal) = (spy.calls(), spy.inner.journal_len());
        let err = edit_invoice(&spy, &id, input("INV/001", DATE, 5), reason, "ca").await;
        assert_eq!(err, Err(AppError::Domain(DomainError::BlankReason)));
        assert_nothing_written(&spy, before, journal);
        assert_eq!(spy.blocks().len(), 1, "only the issue block exists");
    }
}

#[tokio::test]
async fn cancel_without_reason_rejected() {
    // proves I3.1 and I5.1: no reason, no write.
    let spy = ready().await;
    let id = issued(&spy, "INV/001").await;
    for reason in ["", "  \t "] {
        let (before, journal) = (spy.calls(), spy.inner.journal_len());
        let err = cancel_invoice(&spy, &id, reason, "ca").await;
        assert_eq!(err, Err(AppError::Domain(DomainError::BlankReason)));
        assert_nothing_written(&spy, before, journal);
        assert_eq!(spy.blocks().len(), 1, "only the issue block exists");
    }
}

#[tokio::test]
async fn edit_reads_stored_version() {
    // proves I8.3: the version comes from a read, never from an assumed number.
    let spy = ready().await;
    let id = issued(&spy, "INV/001").await;
    edit_invoice(&spy, &id, input("INV/001", DATE, 4), "price fix", "ca")
        .await
        .expect("edit");
    let block = spy.blocks().last().cloned().expect("block");
    assert_eq!(block[0].expected_version, Some(0), "versions start at 0");

    // Other writers move the invoice to version 3 and the index to version 2.
    let index = index_of(DATE);
    bump(&spy, "invoices", &id.0).await;
    bump(&spy, "invoices", &id.0).await;
    bump(&spy, "index", &index).await;
    let invoice_now = stored_version(&spy, "invoices", &id.0).await;
    let index_now = stored_version(&spy, "index", &index).await;
    assert_eq!((invoice_now, index_now), (3, 2));

    edit_invoice(&spy, &id, input("INV/001", DATE, 6), "second fix", "ca")
        .await
        .expect("edit");
    let block = spy.blocks().last().cloned().expect("block");
    assert_eq!(block[0].table, "invoices");
    assert_eq!(block[0].expected_version, Some(3), "the version just read");
    assert_eq!(block[1].table, "index");
    assert_eq!(
        block[1].expected_version,
        Some(2),
        "the index version just read"
    );
}

#[tokio::test]
async fn stale_version_rejected() {
    // proves I8.4: a writer between read and commit gives Conflict and the block is not committed.
    let racing = Racing::new(ready().await, "invoices", &id_of("INV/001", DATE));
    let id = issue_invoice(&racing, input("INV/001", DATE, 3))
        .await
        .expect("issue");
    let index = index_of(DATE);
    let journal = racing.inner.inner.journal_len();

    racing.arm();
    let err = edit_invoice(&racing, &id, input("INV/001", DATE, 5), "late fix", "ca").await;
    assert_eq!(err, Err(AppError::Port(PortError::Conflict)));
    assert_eq!(
        racing.inner.inner.journal_len(),
        journal + 1,
        "only the rival's revision exists"
    );
    assert_eq!(stored_version(&racing, "invoices", &id.0).await, 1);
    assert_eq!(
        stored_version(&racing, "index", &index).await,
        0,
        "index write rolled back"
    );

    racing.arm();
    let err = cancel_invoice(&racing, &id, "late cancel", "ca").await;
    assert_eq!(err, Err(AppError::Port(PortError::Conflict)));
    assert_eq!(racing.inner.inner.journal_len(), journal + 2);
    assert_eq!(
        stored_version(&racing, "index", &index).await,
        0,
        "index write rolled back"
    );
}
