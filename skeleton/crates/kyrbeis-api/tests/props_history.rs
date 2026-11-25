// Property 6: history keeps superseded revisions.
// proves API-2.5
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::router::router;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

async fn call(app: &Router, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", "Bearer placeholder-write-token");
    let body = match body {
        Some(v) => {
            req = req.header("content-type", "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let resp = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// Puts `values` one after another to one document, returns the history rows.
async fn run(values: Vec<u32>) -> Vec<Value> {
    let app = router(
        Arc::new(MemoryWiring::new()),
        &HttpConfig {
            token: Some("placeholder-write-token".into()),
            cors_origins: vec![],
            trusted_proxy: false,
            sandbox_proxy_key: None,
        },
    );
    let (s, v) = call(
        &app,
        Method::POST,
        "/ledgers",
        Some(json!({"name": "books"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let l = v["id"].as_str().unwrap().to_string();
    let uri = format!("/ledgers/{l}/tables");
    let (s, _) = call(&app, Method::POST, &uri, Some(json!({"name": "invoices"}))).await;
    assert_eq!(s, StatusCode::CREATED);
    let id = uuid::Uuid::new_v4().to_string();
    for (i, n) in values.iter().enumerate() {
        let mut w = json!({"table": "invoices", "document_id": id, "op": "put",
            "data": {"n": n}, "actor": "tester", "reason": "r"});
        if i > 0 {
            w["expected_version"] = json!(i as u64 - 1);
        }
        let (s, _) = call(
            &app,
            Method::POST,
            &format!("/ledgers/{l}/blocks"),
            Some(json!({"writes": [w]})),
        )
        .await;
        assert_eq!(s, StatusCode::CREATED);
    }
    let uri = format!("/ledgers/{l}/documents/invoices/{id}/history");
    let (s, v) = call(&app, Method::GET, &uri, None).await;
    assert_eq!(s, StatusCode::OK);
    v.as_array().expect("array").clone()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_history.txt"
        ))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn history_keeps_superseded_revisions(values in proptest::collection::vec(any::<u32>(), 1..8)) {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let rows = rt.block_on(run(values.clone()));
        let n = values.len();
        prop_assert_eq!(rows.len(), n);
        for (i, row) in rows.iter().enumerate() {
            prop_assert_eq!(row["version"].as_u64(), Some(i as u64));
            prop_assert_eq!(row["superseded"].as_bool(), Some(i + 1 < n));
        }
    }
}
