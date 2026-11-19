//! Export and bundle (requirements I10.1, I10.2).
//!
//! API these tests fix for task 9.2 (design: "Bundle JSON", "Export"):
//!
//! ```text
//! app::export::export_invoice(port: &impl Port, id: &InvoiceId)
//!     -> Result<app::bundle::Bundle, AppError>          query; Bundle shaped as "Bundle JSON"
//! app::digest::find_covering_digest(port: &impl Port, newest_seq: u64)
//!     -> Result<DigestView, AppError>   query: smallest tip_seq >= newest_seq, else NoCoveringDigest
//! app::digest::issue_covering_digest(port: &impl Port, newest_seq: u64)
//!     -> Result<(), AppError>           command: issue_digest once unless one already covers it
//! ```
use invoices::app::bundle::Bundle;
use invoices::app::cancel::cancel_invoice;
use invoices::app::digest::{find_covering_digest, issue_covering_digest};
use invoices::app::edit::edit_invoice;
use invoices::app::error::AppError;
use invoices::app::export::{export_invoice, export_with_digest};
use invoices::app::fake_merkle::leaf_of;
use invoices::app::issue::{InvoiceId, issue_invoice};
use invoices::app::port::{AnchorView, Port};
use serde_json::{Value, json};

use crate::support::fixtures::{id_of, input, ready};
use crate::support::merkle::{assert_helper_matches_vectors, verify_inclusion};
use crate::support::spy::Spy;

const DATE: &str = "2025-06-15";
const SAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../verifier/fixtures/bundle.sample.json"
);

/// Invoice 1 is issued, edited and cancelled; invoice 2 is only issued. Seqs of invoice 1: 0, 4, 6.
async fn journal() -> (Spy, InvoiceId) {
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
    (spy, one)
}

fn as_json(bundle: &Bundle) -> Value {
    serde_json::to_value(bundle).expect("bundle serializes")
}

fn text(v: &Value) -> &str {
    v.as_str().expect("string")
}

#[tokio::test]
async fn bundle_holds_every_revision_and_proof() {
    // proves I10.1, I10.2
    assert_helper_matches_vectors();
    let (spy, one) = journal().await;
    let newest = spy.inner.journal_len() as u64 - 1;

    // No covering digest and no permission to issue one: an error, and nothing written.
    let writes = spy.calls().writes();
    assert_eq!(
        export_invoice(&spy, &one).await.err(),
        Some(AppError::NoCoveringDigest)
    );
    assert_eq!(
        find_covering_digest(&spy, newest).await.err(),
        Some(AppError::NoCoveringDigest)
    );
    assert_eq!(
        spy.calls().writes(),
        writes,
        "refused export writes nothing"
    );

    // The command issues one digest; running it again writes nothing.
    issue_covering_digest(&spy, newest)
        .await
        .expect("issues once");
    issue_covering_digest(&spy, newest)
        .await
        .expect("already covered");
    let digest = find_covering_digest(&spy, newest).await.expect("found");
    assert_eq!(
        find_covering_digest(&spy, 0)
            .await
            .expect("covers older seq"),
        digest
    );
    assert_eq!(spy.calls().issue_digest, 1, "digest issued exactly once");
    assert_eq!((digest.tip_seq, digest.tree_size), (newest, newest + 1));

    // Without an anchor row the bundle says so in words.
    let bundle = as_json(
        &export_invoice(&spy, &one)
            .await
            .expect("export without token"),
    );
    assert_eq!(bundle["anchor"], json!("not yet anchored"));
    assert_eq!(spy.calls().issue_digest, 1, "export reused the digest");

    // A reported state is passed through as it is, never awaited.
    spy.inner.set_anchor(
        &digest.id,
        AnchorView {
            state: "pending".into(),
            bitcoin_height: None,
            bitcoin_block_hash: None,
            proof_hex: None,
        },
    );
    let bundle = as_json(&export_invoice(&spy, &one).await.expect("export"));
    assert_eq!(bundle["anchor"]["state"], "pending");

    // Shape and current state.
    assert_eq!(
        (bundle["format"].as_str(), bundle["version"].as_u64()),
        (Some("invoice-trail-bundle"), Some(1))
    );
    assert_eq!(text(&bundle["document_id"]), one.0);
    // The claim names the newest revision of the invoice (H2.1); version stays 1.
    assert_eq!(bundle["newest_version"], 2);
    assert_eq!(bundle["newest_seq"], 6);
    let stored = spy
        .read("invoices", &one.0)
        .await
        .expect("read")
        .expect("exists");
    assert_eq!(bundle["current"], stored.data);
    assert_eq!(bundle["current"]["status"], "cancelled");
    assert_eq!(bundle["current"]["number"], "INV/001");

    // Digest.
    assert_eq!(text(&bundle["digest"]["id"]), digest.id);
    assert_eq!(text(&bundle["digest"]["root"]), digest.root);
    assert_eq!(bundle["digest"]["tip_seq"], newest);
    assert_eq!(bundle["digest"]["tree_size"], newest + 1);

    // Every revision of this invoice, in order, with metadata and a verifying inclusion proof.
    let revisions = bundle["revisions"].as_array().expect("revisions");
    let who = [
        ("invoice-trail", "issued"),
        ("ca-1", "quantity fixed"),
        ("ca-1", "billed twice"),
    ];
    assert_eq!(revisions.len(), 3);
    for (i, (rev, seq)) in revisions.iter().zip([0u64, 4, 6]).enumerate() {
        assert_eq!(
            (rev["seq"].as_u64(), rev["version"].as_u64()),
            (Some(seq), Some(i as u64))
        );
        let c = &rev["canonical"];
        assert_eq!(
            (text(&c["meta"]["actor"]), text(&c["meta"]["reason"])),
            who[i]
        );
        assert!(
            text(&c["meta"]["at"]).ends_with('Z'),
            "canonical.meta.at is set"
        );
        assert_eq!(
            (
                text(&c["document_id"]),
                c["seq"].as_u64(),
                c["table"].as_str()
            ),
            (one.0.as_str(), Some(seq), Some("invoices"))
        );
        assert_eq!(
            text(&rev["leaf_hash"]),
            leaf_of(c),
            "leaf hash rebuilt from the preimage"
        );
        let inc = &rev["inclusion"];
        assert_eq!(
            (inc["leaf_index"].as_u64(), inc["tree_size"].as_u64()),
            (Some(seq), Some(newest + 1))
        );
        let path: Vec<String> = inc["path"]
            .as_array()
            .expect("path")
            .iter()
            .map(|p| text(p).to_owned())
            .collect();
        assert!(
            verify_inclusion(
                seq,
                newest + 1,
                text(&rev["leaf_hash"]),
                &path,
                &digest.root
            ),
            "proof of seq {seq}"
        );
    }
    assert_eq!(revisions[2]["canonical"]["data"], bundle["current"]);

    // Nothing of the other invoice, apart from hashes inside proof paths.
    let whole = serde_json::to_string(&bundle).expect("text");
    assert!(!whole.contains("INV/002"), "no number of another invoice");
    assert!(
        !whole.contains(&id_of("INV/002", DATE)),
        "no id of another invoice"
    );

    // Deterministic sample for the Node verifier tests.
    std::fs::write(
        SAMPLE,
        serde_json::to_string_pretty(&bundle).expect("text") + "\n",
    )
    .expect("write sample");
}

/// Export as one command: with write access it issues a covering digest first; without, it
/// only reads and needs a digest to exist.
#[tokio::test]
async fn export_with_digest_issues_only_when_allowed() {
    let (spy, one) = journal().await;
    assert_eq!(
        export_with_digest(&spy, &one, false).await.err(),
        Some(AppError::NoCoveringDigest)
    );
    assert_eq!(spy.calls().issue_digest, 0);
    let bundle = export_with_digest(&spy, &one, true).await.expect("export");
    assert_eq!(spy.calls().issue_digest, 1);
    export_with_digest(&spy, &one, true).await.expect("again");
    assert_eq!(spy.calls().issue_digest, 1, "an existing digest is reused");
    assert_eq!(as_json(&bundle)["anchor"], json!("not yet anchored"));
}
