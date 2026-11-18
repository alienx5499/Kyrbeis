//! Ledger layout and the issue command (requirements I4.2 to I4.4, I8.1, I8.2, I9.2, I9.5, I12.1).
//!
//! API these tests fix for task 8.2 (design: "Command flows and request counts", "Error Handling"):
//!
//! ```text
//! app::error::AppError   enum (Debug, Clone, PartialEq, Eq), at least:
//!     Domain(DomainError)    a rejected value; nothing was written
//!     Port(PortError)        a ledger failure, including Conflict (I8.4)
//!     DuplicateNumber        number already used under the GSTIN and Financial_Year (I4.3)
//!     IndexFull              the year's index holds 5000 entries; nothing written
//! app::issue::InvoiceId(pub String)    the document id of the issued invoice (Debug, Clone, PartialEq, Eq)
//! app::business::create_business(port: &impl Port, gstin: &Gstin) -> Result<String, AppError>
//!     create_ledger("invoice-trail-" + lowercase GSTIN), then create_table("invoices"),
//!     then create_table("index"). Returns the ledger id. An existing table counts as created
//!     (the Port contract already maps `table_exists` to Ok). 3 requests.
//! app::issue::issue_invoice(port: &impl Port, input: InvoiceInput) -> Result<InvoiceId, AppError>
//!     Actor is the fixed text `invoice-trail` (no editor on issue, design gap 4). In order:
//!       1. build(input)                         (DomainError -> AppError::Domain)
//!       2. read("invoices", invoice_id(..))     must be None, else DuplicateNumber, no write
//!       3. read("index", index_id(fy))          None = new index, Some = send its version
//!       4. Index::push                          DomainError::IndexFull -> AppError::IndexFull
//!       5. ONE commit of two Writes:
//!            ("invoices", invoice id, json::to_value(&invoice), expected_version None)
//!            ("index", index_id(fy), index.to_json(), None if new else Some(stored version))
//!     Exactly 3 requests: 2 reads and 1 commit. The command returns only an id or an error.
//! ```
//!
//! The financial year of an invoice is `date.financial_year()`. GSTIN fixtures are fake.

use invoices::adapters::document::index_document;
use invoices::app::error::AppError;
use invoices::app::issue::issue_invoice;
use invoices::app::port::{Port, Write};
use invoices::domain::fy::InvoiceDate;
use invoices::domain::index::{Index, IndexEntry, MAX_ENTRIES};
use invoices::domain::money::Paisa;

use crate::support::layout::{id_of, index_of, input, ready};

#[tokio::test]
async fn duplicate_number_same_fy_rejected() {
    // proves I4.3: the second issue is rejected before any write.
    let spy = ready().await;
    issue_invoice(&spy, input("INV/001", "2025-06-15"))
        .await
        .expect("first issue");
    let before = spy.calls();
    let journal = spy.inner.journal_len();

    // Same number, same Financial_Year (2025-26), a different date inside it.
    let err = issue_invoice(&spy, input("INV/001", "2026-03-31"))
        .await
        .unwrap_err();

    assert_eq!(err, AppError::DuplicateNumber);
    let after = spy.calls();
    assert_eq!(after.commit, before.commit, "no block was sent");
    assert_eq!(after.writes(), before.writes());
    assert_eq!(spy.inner.journal_len(), journal, "nothing was written");
    assert_eq!(
        after.read - before.read,
        1,
        "rejected right after the invoice read"
    );
    assert_eq!(spy.blocks().len(), 1, "only the first issue committed");
}

#[tokio::test]
async fn same_number_accepted_in_next_financial_year() {
    // proves I4.4: 2026-04-01 starts the next Financial_Year.
    let spy = ready().await;
    issue_invoice(&spy, input("INV/001", "2026-03-31"))
        .await
        .expect("fy 2025-26");
    let second = issue_invoice(&spy, input("INV/001", "2026-04-01"))
        .await
        .expect("fy 2026-27");

    assert_eq!(second.0, id_of("INV/001", "2026-04-01"));
    assert_ne!(
        second.0,
        id_of("INV/001", "2026-03-31"),
        "different year, different id"
    );
    // Each year has its own index document, created once (I9.1).
    let blocks = spy.blocks();
    assert_eq!(blocks.len(), 2);
    for (block, date) in blocks.iter().zip(["2026-03-31", "2026-04-01"]) {
        let index = block
            .iter()
            .find(|w| w.table == "index")
            .expect("index put");
        assert_eq!(index.document_id, index_of(date));
        assert_eq!(
            index.expected_version, None,
            "first issue of a year creates its index"
        );
    }
}

#[tokio::test]
async fn index_full_rejected_writing_nothing() {
    // proves F8 / design Error Handling: IndexFull, nothing written.
    let spy = ready().await;
    let date = "2025-06-15";
    let mut full = Index::new(InvoiceDate::parse(date).expect("date").financial_year());
    for n in 0..MAX_ENTRIES {
        full.push(IndexEntry {
            invoice_id: format!("filler-{n}"),
            number: format!("F/{n}"),
            date: date.to_owned(),
            buyer: "Buyer".to_owned(),
            total: Paisa(1),
            status: "issued".to_owned(),
            kind: "invoice".to_owned(),
        })
        .expect("below the cap");
    }
    let seed = Write {
        table: "index".to_owned(),
        document_id: index_of(date),
        data: index_document(&full),
        actor: "test".to_owned(),
        reason: "fill".to_owned(),
        expected_version: None,
    };
    spy.inner.commit(vec![seed]).await.expect("prefill");
    let before = spy.calls();
    let journal = spy.inner.journal_len();

    let err = issue_invoice(&spy, input("INV/001", date))
        .await
        .unwrap_err();

    assert_eq!(err, AppError::IndexFull);
    assert_eq!(spy.calls().commit, before.commit, "no block was sent");
    assert_eq!(spy.inner.journal_len(), journal, "nothing was written");
    let stored = spy
        .read("invoices", &id_of("INV/001", date))
        .await
        .expect("read");
    assert!(stored.is_none(), "the invoice was not created");
}
