// proves API-1.5, API-1.6, API-2.1, API-2.2, API-2.3, API-2.4, API-2.5, API-2.6:
// the router serves every route over the memory wiring, in process.
mod support;
use axum::http::{Method, StatusCode};
use kyrbeis_ledger::{InclusionProof, verify_consistency, verify_inclusion};
use serde_json::{Value, json};
use support::rig::*;

#[tokio::test]
async fn inclusion_proof_verifies_with_kyrbeis_hash() {
    let app = app();
    let l = ledger(&app).await;
    let ids: Vec<String> = (0..5).map(|_| doc()).collect();
    for (n, id) in ids.iter().enumerate() {
        block(&app, &l, put(id, n as u64, None)).await;
    }
    let (s, v) = call(
        &app,
        Method::POST,
        &format!("/ledgers/{l}/digests"),
        Some(json!({})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let digest = v["id"].as_str().unwrap().to_string();
    let (_, list) = call(&app, Method::GET, &format!("/ledgers/{l}/digests"), None).await;
    let d = &list.as_array().unwrap()[0];
    assert_eq!(d["id"], digest.as_str());
    let root = unhex(d["root"].as_str().unwrap());
    let size = d["tree_size"].as_u64().unwrap();
    assert_eq!(size, 5);
    for seq in 0..size {
        let uri = format!("/ledgers/{l}/proofs/inclusion?seq={seq}&digest={digest}");
        let (s, p) = call(&app, Method::GET, &uri, None).await;
        assert_eq!(s, StatusCode::OK);
        let proof = InclusionProof {
            leaf_index: p["leaf_index"].as_u64().unwrap(),
            tree_size: p["tree_size"].as_u64().unwrap(),
            path: p["path"]
                .as_array()
                .unwrap()
                .iter()
                .map(|h| unhex(h.as_str().unwrap()))
                .collect(),
        };
        assert!(verify_inclusion(
            &unhex(p["leaf_hash"].as_str().unwrap()),
            &proof,
            &root
        ));
    }
    let uri = format!("/ledgers/{l}/proofs/inclusion?seq={size}&digest={digest}");
    let (s, v) = call(&app, Method::GET, &uri, None).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::BAD_REQUEST, json!("proof_out_of_range"))
    );
}

#[tokio::test]
async fn consistency_proof_links_two_digests() {
    let app = app();
    let l = ledger(&app).await;
    block(&app, &l, put(&doc(), 1, None)).await;
    let (_, a) = call(
        &app,
        Method::POST,
        &format!("/ledgers/{l}/digests"),
        Some(json!({})),
    )
    .await;
    block(&app, &l, put(&doc(), 2, None)).await;
    block(&app, &l, put(&doc(), 3, None)).await;
    let (_, b) = call(
        &app,
        Method::POST,
        &format!("/ledgers/{l}/digests"),
        Some(json!({})),
    )
    .await;
    let (_, list) = call(&app, Method::GET, &format!("/ledgers/{l}/digests"), None).await;
    let root_of = |id: &Value| {
        let row = list
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["id"] == *id)
            .unwrap();
        unhex(row["root"].as_str().unwrap())
    };
    let uri = format!(
        "/ledgers/{l}/proofs/consistency?from={}&to={}",
        a["id"].as_str().unwrap(),
        b["id"].as_str().unwrap()
    );
    let (s, p) = call(&app, Method::GET, &uri, None).await;
    assert_eq!(s, StatusCode::OK);
    let proof = kyrbeis_ledger::ConsistencyProof {
        old_size: p["old_size"].as_u64().unwrap(),
        new_size: p["new_size"].as_u64().unwrap(),
        path: p["path"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| unhex(h.as_str().unwrap()))
            .collect(),
    };
    assert!(verify_consistency(
        &root_of(&a["id"]),
        &root_of(&b["id"]),
        &proof
    ));
}
