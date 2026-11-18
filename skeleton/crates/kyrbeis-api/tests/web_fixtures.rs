// proves H11.1: one real reply per API route the web apps use, kept in
// skeleton/fixtures/api/. Regenerate with UPDATE_FIXTURES=1; the drift test
// fails when a fresh reply differs from the committed file.
// The wiring is in memory: counter ids, counter clock, fixed document ids.
use crate::support::fixture_rig::{DOC, get, post, router_for, write};
use crate::support::synthetic::receipts;
use axum::http::StatusCode;
use kyrbeis_anchoring::app::memory::calendar::MemoryCalendar;
use kyrbeis_api::backend::{LedgerReads, LoopPasses};
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_ledger::domain::journal::LedgerId;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/api")
}

/// Every route's reply, in file-name order.
async fn fresh() -> Vec<(&'static str, Value)> {
    let wiring = Arc::new(MemoryWiring::with_calendar(MemoryCalendar::new(
        receipts(),
        None,
    )));
    let app = router_for(wiring.clone());
    let ledger = post(
        &app,
        "/ledgers",
        json!({"name": "books"}),
        StatusCode::CREATED,
    )
    .await;
    let l = ledger["id"].as_str().expect("ledger id").to_string();
    let t = format!("/ledgers/{l}/tables");
    post(&app, &t, json!({"name": "invoices"}), StatusCode::CREATED).await;
    let b = format!("/ledgers/{l}/blocks");
    post(&app, &b, write(0, None), StatusCode::CREATED).await;
    let d = format!("/ledgers/{l}/digests");
    // Digest A covers block 0 only; digest B (newer) covers both blocks.
    post(&app, &d, json!({}), StatusCode::CREATED).await;
    post(&app, &b, write(1, Some(0)), StatusCode::CREATED).await;
    let issued = post(&app, &d, json!({}), StatusCode::CREATED).await;
    let digest = issued["id"].as_str().expect("digest id").to_string();

    let lid = LedgerId::new(l.clone());
    let mut all = wiring.list_digests(&lid).await.expect("digests");
    assert_eq!(all.len(), 2);
    all.sort_by_key(|(_, dg)| dg.tree_size);
    let (did, dg) = all.pop().expect("digest B");
    assert_eq!(did.as_str(), digest);
    wiring.outbox.push(&lid, &did, &dg);
    wiring.anchor_pass().await.expect("anchor pass");

    let doc = format!("/ledgers/{l}/documents/invoices/{DOC}");
    let sandbox = router_for(MemoryWiring::with_sandbox());
    vec![
        (
            "anchor",
            get(&app, &format!("/ledgers/{l}/anchors/{digest}")).await,
        ),
        ("digests", get(&app, &d).await),
        ("document", get(&app, &doc).await),
        (
            "head",
            get(&app, &format!("{doc}/head?digest={digest}")).await,
        ),
        ("history", get(&app, &format!("{doc}/history")).await),
        ("inclusion", inclusion(&app, &l, 1, &digest).await),
        ("inclusion_seq0", inclusion(&app, &l, 0, &digest).await),
        ("inclusion_seq1", inclusion(&app, &l, 1, &digest).await),
        ("ledger", ledger),
        (
            "sandbox",
            post(&sandbox, "/sandbox", json!({}), StatusCode::OK).await,
        ),
        ("verify", get(&app, &format!("/ledgers/{l}/verify")).await),
    ]
}

async fn inclusion(app: &axum::Router, l: &str, seq: u64, digest: &str) -> Value {
    let uri = format!("/ledgers/{l}/proofs/inclusion?seq={seq}&digest={digest}");
    get(app, &uri).await
}

fn text(v: &Value) -> String {
    format!("{}\n", serde_json::to_string_pretty(v).expect("json"))
}

#[tokio::test]
async fn web_fixtures_are_written_on_request() {
    let replies = fresh().await;
    assert_eq!(replies.len(), 11);
    assert!(replies.iter().all(|(_, v)| !v.is_null()));
    if std::env::var("UPDATE_FIXTURES").as_deref() == Ok("1") {
        std::fs::create_dir_all(dir()).expect("fixture dir");
        for (name, v) in &replies {
            std::fs::write(dir().join(format!("{name}.json")), text(v)).expect("write");
        }
    }
}

#[tokio::test]
async fn web_fixtures_match_fresh_replies() {
    for (name, v) in fresh().await {
        let path = dir().join(format!("{name}.json"));
        let committed = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{}: {e}; run UPDATE_FIXTURES=1", path.display()));
        assert_eq!(
            committed,
            text(&v),
            "{name}.json drifted; run UPDATE_FIXTURES=1 and review"
        );
    }
}
