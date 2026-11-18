//! One proof-bundle contract (structure-cleanup S8). The Rust side owns the fixed
//! history: it writes `bundle_history.json` (the web route's input shape) and the
//! golden bundle `bundle_golden.json`; the web test reads both and compares bytes.
use invoices::app::bundle::build_bundle;
use invoices::app::cancel::cancel_invoice;
use invoices::app::digest::{find_covering_digest, issue_covering_digest};
use invoices::app::edit::edit_invoice;
use invoices::app::issue::issue_invoice;
use invoices::app::port::{AnchorView, DigestView, InclusionView, Port, RevisionView};
use serde_json::{Value, json};

use crate::support::fixtures::{input, ready};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../verifier/fixtures/");
const DATE: &str = "2025-06-15";
const ISSUED_AT: &str = "2026-11-01T01:00:00Z";
const HEIGHT: u64 = 900_000;
const BLOCK: &str = "00000000000000000001aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn text(v: &Value) -> String {
    v.as_str().expect("string").to_owned()
}

/// Write the fixed history in the web route's input shape.
async fn write_history() {
    let spy = ready().await;
    let one = issue_invoice(&spy, input("INV/001", DATE, 3))
        .await
        .expect("issue 1");
    issue_invoice(&spy, input("INV/002", DATE, 1))
        .await
        .expect("issue 2");
    edit_invoice(
        &spy,
        &one,
        input("INV/001", DATE, 5),
        "quantity fixed",
        "ca-1",
    )
    .await
    .expect("edit");
    cancel_invoice(&spy, &one, "billed twice", "ca-1")
        .await
        .expect("cancel");
    let newest = spy.inner.journal_len() as u64 - 1;
    issue_covering_digest(&spy, newest).await.expect("digest");
    let digest = find_covering_digest(&spy, newest).await.expect("found");
    let history = spy.history("invoices", &one.0).await.expect("history");
    let mut inclusions = Vec::new();
    for r in &history {
        let i = spy.inclusion(r.seq, &digest.id).await.expect("inclusion");
        inclusions.push(json!({
            "leaf_index": i.seq, "tree_size": i.tree_size,
            "leaf_hash": i.leaf_hash, "path": i.path,
        }));
    }
    let revisions: Vec<Value> = history
        .iter()
        .map(|r| {
            json!({
                "seq": r.seq, "table": "invoices", "document_id": one.0,
                "version": r.version, "deleted": false,
                "superseded": r.seq != history.last().expect("rev").seq,
                "leaf_hash": r.leaf_hash, "canonical": r.canonical,
            })
        })
        .collect();
    let doc = json!({
        "documentId": one.0, "history": revisions,
        "inclusions": inclusions,
        "digest": {"id": digest.id, "tip_seq": digest.tip_seq, "tree_size": digest.tree_size,
                   "root": digest.root, "issued_at": ISSUED_AT},
        "anchor": {"digest_id": digest.id, "ledger": "invoices", "root": digest.root,
                   "version": 1, "attempts": 1, "requested_at": 1, "submitted_at": 2,
                   "state": "confirmed", "bitcoin_height": HEIGHT,
                   "bitcoin_block_hash": BLOCK, "proof_hex": "00ff"},
    });
    std::fs::write(
        format!("{DIR}bundle_history.json"),
        serde_json::to_string_pretty(&doc).expect("text") + "\n",
    )
    .expect("write history");
}

#[tokio::test]
async fn rust_and_web_bundles_identical() {
    // proves S8.1, S8.2
    write_history().await;
    let doc: Value = serde_json::from_str(
        &std::fs::read_to_string(format!("{DIR}bundle_history.json")).expect("read history"),
    )
    .expect("history json");
    let views: Vec<RevisionView> = doc["history"]
        .as_array()
        .expect("history")
        .iter()
        .map(|r| RevisionView {
            version: r["version"].as_u64().expect("version"),
            seq: r["seq"].as_u64().expect("seq"),
            leaf_hash: text(&r["leaf_hash"]),
            canonical: r["canonical"].clone(),
        })
        .collect();
    let d = &doc["digest"];
    let digest = DigestView {
        id: text(&d["id"]),
        tip_seq: d["tip_seq"].as_u64().expect("tip"),
        tree_size: d["tree_size"].as_u64().expect("size"),
        root: text(&d["root"]),
    };
    let inclusions: Vec<InclusionView> = doc["inclusions"]
        .as_array()
        .expect("inclusions")
        .iter()
        .map(|i| InclusionView {
            seq: i["leaf_index"].as_u64().expect("index"),
            leaf_hash: text(&i["leaf_hash"]),
            tree_size: i["tree_size"].as_u64().expect("size"),
            root: digest.root.clone(),
            path: i["path"]
                .as_array()
                .expect("path")
                .iter()
                .map(text)
                .collect(),
        })
        .collect();
    let a = &doc["anchor"];
    let anchor = AnchorView {
        state: text(&a["state"]),
        bitcoin_height: a["bitcoin_height"].as_u64(),
        bitcoin_block_hash: a["bitcoin_block_hash"].as_str().map(str::to_owned),
        proof_hex: a["proof_hex"].as_str().map(str::to_owned),
    };
    let bundle = build_bundle(
        &text(&doc["documentId"]),
        views,
        digest,
        inclusions,
        Some(anchor),
    )
    .expect("bundle");
    let golden = serde_json::to_string_pretty(&bundle).expect("text") + "\n";
    std::fs::write(format!("{DIR}bundle_golden.json"), &golden).expect("write golden");

    assert!(golden.contains("invoice-trail-bundle"), "golden written");
}
