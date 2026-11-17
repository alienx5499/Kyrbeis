// proves H2.4: the head route returns the newest revision of a document at or
// below a digest's tip, with an inclusion proof that verifies against it.
use crate::support::rig::*;
use axum::http::{Method, StatusCode};
use kyrbeis_ledger::{InclusionProof, verify_inclusion};
use serde_json::{Value, json};

async fn issue(app: &axum::Router, l: &str) -> String {
    let uri = format!("/ledgers/{l}/digests");
    let (s, v) = call(app, Method::POST, &uri, Some(json!({}))).await;
    assert_eq!(s, StatusCode::CREATED);
    v["id"].as_str().unwrap().to_string()
}

async fn digest_row(app: &axum::Router, l: &str, id: &str) -> Value {
    let (_, list) = call(app, Method::GET, &format!("/ledgers/{l}/digests"), None).await;
    list.as_array()
        .unwrap()
        .iter()
        .find(|d| d["id"] == id)
        .unwrap()
        .clone()
}

fn proof_of(v: &Value) -> InclusionProof {
    InclusionProof {
        leaf_index: v["leaf_index"].as_u64().unwrap(),
        tree_size: v["tree_size"].as_u64().unwrap(),
        path: v["path"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| unhex(h.as_str().unwrap()))
            .collect(),
    }
}

#[tokio::test]
async fn head_at_older_digest_returns_older_revision() {
    let app = app();
    let l = ledger(&app).await;
    let id = doc();
    block(&app, &l, put(&id, 1, None)).await;
    block(&app, &l, put(&id, 2, Some(0))).await;
    let old = issue(&app, &l).await;
    block(&app, &l, put(&doc(), 9, None)).await;
    block(&app, &l, put(&id, 3, Some(1))).await;
    let new = issue(&app, &l).await;
    let (_, hist) = call(
        &app,
        Method::GET,
        &format!("/ledgers/{l}/documents/invoices/{id}/history"),
        None,
    )
    .await;
    let hist = hist.as_array().unwrap().clone();
    assert_eq!(hist.len(), 3);

    for (digest, want) in [(&old, &hist[1]), (&new, &hist[2])] {
        let uri = format!("/ledgers/{l}/documents/invoices/{id}/head?digest={digest}");
        let (s, h) = call(&app, Method::GET, &uri, None).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(h["version"], want["version"]);
        assert_eq!(h["seq"], want["seq"]);
        assert_eq!(h["leaf_hash"], want["leaf_hash"]);
        let row = digest_row(&app, &l, digest).await;
        assert!(h["seq"].as_u64().unwrap() <= row["tip_seq"].as_u64().unwrap());
        assert!(verify_inclusion(
            &unhex(h["leaf_hash"].as_str().unwrap()),
            &proof_of(&h["inclusion"]),
            &unhex(row["root"].as_str().unwrap()),
        ));
    }
    assert!(hist[1]["version"].as_u64() < hist[2]["version"].as_u64());

    let missing = format!(
        "/ledgers/{l}/documents/invoices/{}/head?digest={new}",
        doc()
    );
    let (s, v) = call(&app, Method::GET, &missing, None).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::NOT_FOUND, json!("unknown_document"))
    );
    let bad = format!("/ledgers/{l}/documents/invoices/{id}/head?digest=nope");
    let (s, v) = call(&app, Method::GET, &bad, None).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::NOT_FOUND, json!("unknown_digest"))
    );
    let none = format!("/ledgers/{l}/documents/invoices/{id}/head");
    let (s, v) = call(&app, Method::GET, &none, None).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::BAD_REQUEST, json!("bad_request"))
    );
}
