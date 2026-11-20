// proves API-1.5, API-1.6, API-2.1, API-2.2, API-2.3, API-2.4, API-2.5, API-2.6:
// the router serves every route over the memory wiring, in process.
use crate::support::rig::*;
use axum::http::{Method, StatusCode};
use serde_json::json;

#[tokio::test]
async fn post_block_then_get_history() {
    let app = app();
    let l = ledger(&app).await;
    let id = doc();
    let (s, v) = block(&app, &l, put(&id, 1, None)).await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(v["height"], 0);
    let (s, v) = call(
        &app,
        Method::GET,
        &format!("/ledgers/{l}/documents/invoices/{id}/history"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let rows = v.as_array().expect("array");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["document_id"], id.as_str());
    assert_eq!(rows[0]["version"], 0);
    let (s, v) = call(
        &app,
        Method::GET,
        &format!("/ledgers/{l}/documents/invoices/{id}"),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["canonical"]["data"]["n"], 1);
}

#[tokio::test]
async fn history_shows_superseded_versions() {
    let app = app();
    let l = ledger(&app).await;
    let id = doc();
    assert_eq!(
        block(&app, &l, put(&id, 1, None)).await.0,
        StatusCode::CREATED
    );
    let (s, v) = block(&app, &l, put(&id, 2, Some(0))).await;
    assert_eq!((s, v["height"].clone()), (StatusCode::CREATED, json!(1)));
    let (_, v) = call(
        &app,
        Method::GET,
        &format!("/ledgers/{l}/documents/invoices/{id}/history"),
        None,
    )
    .await;
    let rows = v.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (rows[0]["version"].clone(), rows[0]["superseded"].clone()),
        (json!(0), json!(true))
    );
    assert_eq!(
        (rows[1]["version"].clone(), rows[1]["superseded"].clone()),
        (json!(1), json!(false))
    );
}

#[tokio::test]
async fn stale_expected_version_is_409_and_unknowns_are_404() {
    let app = app();
    let l = ledger(&app).await;
    let id = doc();
    block(&app, &l, put(&id, 1, None)).await;
    let (s, v) = block(&app, &l, put(&id, 2, Some(7))).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::CONFLICT, json!("version_conflict"))
    );
    let (s, v) = call(
        &app,
        Method::GET,
        &format!("/ledgers/{l}/documents/invoices/{}", doc()),
        None,
    )
    .await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::NOT_FOUND, json!("unknown_document"))
    );
    let (s, v) = call(&app, Method::GET, "/ledgers/nope/digests", None).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::NOT_FOUND, json!("unknown_ledger"))
    );
    let (s, v) = call(
        &app,
        Method::GET,
        &format!("/ledgers/{l}/anchors/missing"),
        None,
    )
    .await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::NOT_FOUND, json!("unknown_anchor"))
    );
}

#[tokio::test]
async fn malformed_requests_are_400_with_an_error_body() {
    let app = app();
    let l = ledger(&app).await;
    let (s, v) = block(&app, &l, json!({"writes": []})).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::BAD_REQUEST, json!("empty_block"))
    );
    let (s, v) = block(&app, &l, json!({"nonsense": 1})).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::BAD_REQUEST, json!("bad_request"))
    );
    let (s, v) = call(
        &app,
        Method::GET,
        &format!("/ledgers/{l}/proofs/inclusion?digest=x"),
        None,
    )
    .await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::BAD_REQUEST, json!("bad_request"))
    );
}

#[tokio::test]
async fn health_verify_and_unknown_ledger_verify() {
    let app = app();
    let (s, _) = call(&app, Method::GET, "/health", None).await;
    assert_eq!(s, StatusCode::OK);
    let l = ledger(&app).await;
    block(&app, &l, put(&doc(), 1, None)).await;
    let (s, v) = call(&app, Method::GET, &format!("/ledgers/{l}/verify"), None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["findings"], json!([]));
    assert_eq!(v["clean"], true);
    let (s, v) = call(&app, Method::GET, "/ledgers/nope/verify", None).await;
    assert_eq!(
        (s, v["error"].clone()),
        (StatusCode::NOT_FOUND, json!("unknown_ledger"))
    );
}

// A second digest at the same tree size is 409 `digest_exists`, not 500.
#[tokio::test]
async fn second_digest_at_same_size_is_409_digest_exists() {
    let app = app();
    let l = ledger(&app).await;
    block(&app, &l, put(&doc(), 1, None)).await;
    let uri = format!("/ledgers/{l}/digests");
    let (s, _) = call(&app, Method::POST, &uri, None).await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, v) = call(&app, Method::POST, &uri, None).await;
    assert_eq!(s, StatusCode::CONFLICT);
    assert_eq!(
        v,
        json!({"error": "digest_exists", "message": "a digest already covers this tree size"})
    );
}
