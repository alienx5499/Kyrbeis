//! Issue command: index in the same block, request counts, business creation, paisa strings
//! (requirements I4.2, I8.1, I8.2, I9.2, I9.5, I12.1). Second half of `ledger_layout`.
use invoices::adapters::document::{index_from_value, to_value};
use invoices::app::business::create_business;
use invoices::app::issue::{InvoiceId, issue_invoice};
use invoices::app::port::Port;
use invoices::domain::invoice::build;
use serde_json::Value;

use crate::support::layout::{id_of, index_of, input, ready, seller};
use crate::support::spy::Spy;

#[tokio::test]
async fn index_updated_in_same_block_as_invoice() {
    // proves I9.2, I8.2, I9.5
    let spy = ready().await;
    let date = "2025-06-15";

    let id: InvoiceId = issue_invoice(&spy, input("INV/001", date))
        .await
        .expect("first");
    assert_eq!(id.0, id_of("INV/001", date));

    // First issue: one block, the invoice put (create-only) and the index put (creates it).
    let blocks = spy.blocks();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].len(), 2);
    let invoice_put = blocks[0]
        .iter()
        .find(|w| w.table == "invoices")
        .expect("invoice put");
    let index_put = blocks[0]
        .iter()
        .find(|w| w.table == "index")
        .expect("index put");
    assert_eq!(invoice_put.document_id, id.0);
    assert_eq!(invoice_put.expected_version, None);
    assert_eq!(invoice_put.actor, "invoice-trail");
    let built = build(input("INV/001", date)).expect("build");
    assert_eq!(invoice_put.data, to_value(&built));
    assert_eq!(index_put.document_id, index_of(date));
    assert_eq!(
        index_put.expected_version, None,
        "the index does not exist yet"
    );
    let index = index_from_value(&index_put.data).expect("index document");
    assert_eq!(index.entries().len(), 1);
    assert_eq!(index.entries()[0].invoice_id, id.0);
    assert_eq!(index.entries()[0].number, "INV/001");
    assert_eq!(index.entries()[0].total, built.totals.total);

    // Both landed together: consecutive journal positions, versions from 0.
    let inv = spy
        .read("invoices", &id.0)
        .await
        .expect("read")
        .expect("stored");
    let idx = spy
        .read("index", &index_of(date))
        .await
        .expect("read")
        .expect("stored");
    assert_eq!((inv.version, idx.version), (0, 0));
    assert_eq!(idx.seq.abs_diff(inv.seq), 1);

    // Later issue: the index put carries the version stored just before.
    let second = issue_invoice(&spy, input("INV/002", "2025-06-16"))
        .await
        .expect("second");
    let blocks = spy.blocks();
    assert_eq!(blocks.len(), 2);
    let invoice_put = blocks[1]
        .iter()
        .find(|w| w.table == "invoices")
        .expect("invoice put");
    let index_put = blocks[1]
        .iter()
        .find(|w| w.table == "index")
        .expect("index put");
    assert_eq!(invoice_put.expected_version, None);
    assert_eq!(
        index_put.expected_version,
        Some(0),
        "stored version of the index"
    );
    assert_eq!(invoice_put.document_id, second.0);
    let index = index_from_value(&index_put.data).expect("index document");
    let numbers: Vec<&str> = index.entries().iter().map(|e| e.number.as_str()).collect();
    assert_eq!(numbers, ["INV/001", "INV/002"]);
    let idx = spy
        .read("index", &index_of(date))
        .await
        .expect("read")
        .expect("stored");
    assert_eq!(idx.version, 1);
}

#[tokio::test]
async fn issue_makes_three_requests() {
    // proves I12.1 / design "Command flows": GET invoice, GET index, POST block.
    let spy = ready().await;
    for (n, number) in ["INV/001", "INV/002"].into_iter().enumerate() {
        let before = spy.calls();
        issue_invoice(&spy, input(number, "2025-06-15"))
            .await
            .expect("issue");
        let after = spy.calls();
        assert_eq!(
            after.read - before.read,
            2,
            "issue {n}: invoice and index reads"
        );
        assert_eq!(after.commit - before.commit, 1, "issue {n}: one block");
        assert_eq!(
            after.total() - before.total(),
            3,
            "issue {n}: three requests"
        );
    }
}

#[tokio::test]
async fn business_create_names_ledger_and_tables() {
    // proves I8.1
    let spy = Spy::default();
    let ledger_id = create_business(&spy, &seller()).await.expect("create");

    assert_eq!(
        *spy.ledger_names.lock().expect("lock"),
        ["invoice-trail-27aaaaa0000a1z5"]
    );
    assert_eq!(
        *spy.tables.lock().expect("lock"),
        [
            (ledger_id.clone(), "invoices".to_owned()),
            (ledger_id.clone(), "index".to_owned())
        ],
        "both tables go into the ledger just created"
    );
    assert_eq!(
        *spy.ledger_ids.lock().expect("lock"),
        std::slice::from_ref(&ledger_id)
    );
    assert!(!ledger_id.is_empty());
    let calls = spy.calls();
    assert_eq!((calls.create_ledger, calls.create_table), (1, 2));
    assert_eq!(calls.total(), 3);
    assert_eq!(calls.commit, 0, "creating a business writes no revision");
}

#[tokio::test]
async fn business_create_treats_existing_table_as_created() {
    // proves I8.1: a table that already exists does not fail the command.
    let spy = Spy::default();
    spy.create_table("fake-ledger", "invoices")
        .await
        .expect("pre-existing table");
    let baseline = spy.calls().total();

    let ledger_id = create_business(&spy, &seller()).await.expect("create");

    assert_eq!(*spy.ledger_ids.lock().expect("lock"), [ledger_id]);
    assert_eq!(
        spy.calls().total() - baseline,
        3,
        "still ledger plus two tables"
    );
    // Both tables are usable afterwards.
    assert!(spy.read("invoices", "x").await.expect("table").is_none());
    assert!(spy.read("index", "x").await.expect("table").is_none());
}

/// The recorded invoice document is plain JSON with paisa strings (I6.5).
#[tokio::test]
async fn issued_document_stores_money_as_paisa_strings() {
    let spy = ready().await;
    issue_invoice(&spy, input("INV/001", "2025-06-15"))
        .await
        .expect("issue");
    let stored = spy
        .read("invoices", &id_of("INV/001", "2025-06-15"))
        .await
        .expect("read")
        .expect("stored");
    let text = serde_json::to_string(&stored.data).expect("json");
    assert!(
        text.contains("\"354000\""),
        "total 3 x 1000.00 + 18% is 354000 paisa: {text}"
    );
    assert!(matches!(stored.data, Value::Object(_)));
}
