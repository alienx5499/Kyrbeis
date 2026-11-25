//! In-process router rig shared by the route tests: memory wiring, a placeholder token, JSON calls.
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::router::router;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

pub fn app() -> Router {
    router(
        Arc::new(MemoryWiring::new()),
        &HttpConfig {
            token: Some("placeholder-write-token".into()),
            cors_origins: vec![],
            trusted_proxy: false,
            sandbox_proxy_key: None,
        },
    )
}

pub async fn call(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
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
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

pub fn doc() -> String {
    uuid::Uuid::new_v4().to_string()
}

pub fn put(id: &str, n: u64, expected: Option<u64>) -> Value {
    let mut w = json!({"table": "invoices", "document_id": id, "op": "put",
        "data": {"n": n}, "actor": "tester", "reason": "r"});
    if let Some(e) = expected {
        w["expected_version"] = json!(e);
    }
    json!({"writes": [w]})
}

pub async fn ledger(app: &Router) -> String {
    let (s, v) = call(
        app,
        Method::POST,
        "/ledgers",
        Some(json!({"name": "books"})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let id = v["id"].as_str().expect("ledger id").to_string();
    let uri = format!("/ledgers/{id}/tables");
    let (s, _) = call(app, Method::POST, &uri, Some(json!({"name": "invoices"}))).await;
    assert_eq!(s, StatusCode::CREATED);
    id
}

pub async fn block(app: &Router, l: &str, body: Value) -> (StatusCode, Value) {
    call(
        app,
        Method::POST,
        &format!("/ledgers/{l}/blocks"),
        Some(body),
    )
    .await
}

pub fn unhex(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}
