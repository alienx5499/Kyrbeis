// proves API-5.1, API-5.2, API-5.3, API-5.4: body cap, media type, float
// rejection and CORS from the configured origins.
use axum::Router;
use axum::body::{Body, Bytes, HttpBody};
use axum::http::{Request, StatusCode};
use http_body::Frame;
use http_body_util::BodyExt;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::router::router;
use serde_json::{Value, json};
use std::convert::Infallible;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;
use tower::ServiceExt;

const AUTH: &str = "Bearer placeholder-write-token";
const ORIGIN: &str = "https://console.example";

fn app(origins: &[&str]) -> Router {
    let cfg = HttpConfig {
        token: Some("placeholder-write-token".into()),
        cors_origins: origins.iter().map(|o| o.to_string()).collect(),
        trusted_proxy: false,
        sandbox_proxy_key: None,
    };
    router(Arc::new(MemoryWiring::new()), &cfg)
}

async fn post(app: &Router, uri: &str, ctype: Option<&str>, body: String) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method("POST")
        .uri(uri)
        .header("authorization", AUTH);
    if let Some(c) = ctype {
        req = req.header("content-type", c);
    }
    let resp = app
        .clone()
        .oneshot(req.body(Body::from(body)).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn ledger(app: &Router) -> String {
    let body = json!({"name": "books"}).to_string();
    let (_, v) = post(app, "/ledgers", Some("application/json"), body).await;
    let id = v["id"].as_str().unwrap().to_string();
    let body = json!({"name": "invoices"}).to_string();
    post(
        app,
        &format!("/ledgers/{id}/tables"),
        Some("application/json"),
        body,
    )
    .await;
    id
}

fn block_with(data: &str) -> String {
    let id = uuid::Uuid::new_v4();
    format!(
        r#"{{"writes":[{{"table":"invoices","document_id":"{id}","op":"put","data":{data},"actor":"t"}}]}}"#
    )
}

#[tokio::test]
async fn body_cap() {
    let app = app(&[]);
    let big = json!({"name": "x".repeat(1_048_577)}).to_string();
    let (s, v) = post(&app, "/ledgers", Some("application/json"), big).await;
    assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(v["error"], "payload_too_large");
    // Under the cap the body is read and handled.
    let ok = json!({"name": "x".repeat(1_000_000)}).to_string();
    let (s, _) = post(&app, "/ledgers", Some("application/json"), ok).await;
    assert_ne!(s, StatusCode::PAYLOAD_TOO_LARGE);
}

/// A body that never yields a frame and never ends.
struct Stalled;

impl HttpBody for Stalled {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        Poll::Pending
    }
}

// proves H5.6
#[tokio::test]
async fn content_length_over_cap_rejected_before_body_read() {
    let req = Request::builder()
        .method("POST")
        .uri("/ledgers")
        .header("authorization", AUTH)
        .header("content-type", "application/json")
        .header("content-length", "1048577")
        .body(Body::new(Stalled))
        .unwrap();
    let resp = tokio::time::timeout(Duration::from_secs(5), app(&[]).oneshot(req))
        .await
        .expect("413 must come from the header, without reading the body")
        .unwrap();
    assert_eq!(resp.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn non_json_is_415() {
    let app = app(&[]);
    let body = json!({"name": "books"}).to_string();
    for ctype in [
        Some("text/plain"),
        Some("application/x-www-form-urlencoded"),
        None,
    ] {
        let (s, v) = post(&app, "/ledgers", ctype, body.clone()).await;
        assert_eq!(s, StatusCode::UNSUPPORTED_MEDIA_TYPE);
        assert_eq!(v["error"], "unsupported_media_type");
    }
    let (s, _) = post(
        &app,
        "/ledgers",
        Some("application/json; charset=utf-8"),
        body,
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
}

#[tokio::test]
async fn floats_rejected() {
    let app = app(&[]);
    let l = ledger(&app).await;
    let uri = format!("/ledgers/{l}/blocks");
    for data in [
        r#"{"n":1.5}"#,
        r#"{"n":1.0}"#,
        r#"{"a":[1,{"b":-0.25}]}"#,
        r#"{"n":9007199254740992}"#,
        r#"{"n":-9007199254740992}"#,
        r#"{"n":18446744073709551615}"#,
        r#"{"n":1e3}"#,
    ] {
        let (s, v) = post(&app, &uri, Some("application/json"), block_with(data)).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{data}");
        assert_eq!(v["error"], "float_rejected", "{data}");
    }
    for data in [
        r#"{"n":9007199254740991}"#,
        r#"{"n":-9007199254740991}"#,
        r#"{"n":0}"#,
    ] {
        let (s, _) = post(&app, &uri, Some("application/json"), block_with(data)).await;
        assert_eq!(s, StatusCode::CREATED, "{data}");
    }
}

#[tokio::test]
async fn malformed_json_is_still_bad_request() {
    let app = app(&[]);
    let (s, v) = post(&app, "/ledgers", Some("application/json"), "{".into()).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v["error"], "bad_request");
}

async fn get_with_origin(app: &Router, origin: &str) -> Option<String> {
    let req = Request::builder()
        .uri("/health")
        .header("origin", origin)
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    resp.headers()
        .get("access-control-allow-origin")
        .map(|v| v.to_str().unwrap().to_string())
}

#[tokio::test]
async fn cors_allows_only_configured_origins() {
    let with = app(&[ORIGIN]);
    assert_eq!(
        get_with_origin(&with, ORIGIN).await.as_deref(),
        Some(ORIGIN)
    );
    assert_eq!(get_with_origin(&with, "https://evil.example").await, None);
    let none = app(&[]);
    assert_eq!(get_with_origin(&none, ORIGIN).await, None);
}

#[tokio::test]
async fn cors_preflight_for_configured_origin() {
    let app = app(&[ORIGIN]);
    let req = Request::builder()
        .method("OPTIONS")
        .uri("/ledgers")
        .header("origin", ORIGIN)
        .header("access-control-request-method", "POST")
        .header(
            "access-control-request-headers",
            "authorization,content-type",
        )
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert!(resp.status().is_success());
    assert_eq!(
        resp.headers().get("access-control-allow-origin").unwrap(),
        ORIGIN
    );
}
