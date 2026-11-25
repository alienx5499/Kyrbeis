//! Seeding for the web fixtures: an invoice-shaped document with two blocks and two digests.
use crate::support::rig::call;
use axum::Router;
use axum::http::{Method, StatusCode};
use kyrbeis_api::backend::Backend;
use kyrbeis_api::clock::FakeLoopClock;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::router::router_with_clock;
use serde_json::{Value, json};
use std::sync::Arc;

pub const DOC: &str = "00000000-0000-4000-8000-000000000001";

pub fn router_for(backend: Arc<dyn Backend>) -> Router {
    let cfg = HttpConfig {
        token: Some("placeholder-write-token".into()),
        cors_origins: vec![],
        trusted_proxy: false,
        sandbox_proxy_key: None,
    };
    router_with_clock(backend, &cfg, Arc::new(FakeLoopClock::new(1_000_000)))
}

pub async fn get(app: &Router, uri: &str) -> Value {
    let (s, v) = call(app, Method::GET, uri, None).await;
    assert_eq!(s, StatusCode::OK, "{uri}: {v}");
    v
}

pub async fn post(app: &Router, uri: &str, body: Value, want: StatusCode) -> Value {
    let (s, v) = call(app, Method::POST, uri, Some(body)).await;
    assert_eq!(s, want, "{uri}: {v}");
    v
}

/// One invoice revision: money is a decimal string of paisa, the number never changes.
pub fn write(version: u64, expected: Option<u64>) -> Value {
    let total = format!("{}", 100_000 + version * 5_000);
    let mut w = json!({"table": "invoices", "document_id": DOC, "op": "put",
        "data": {"number": "INV-2026-0001", "status": "issued", "total_paisa": total},
        "actor": "tester", "reason": "r"});
    if let Some(e) = expected {
        w["expected_version"] = json!(e);
    }
    json!({"writes": [w]})
}
