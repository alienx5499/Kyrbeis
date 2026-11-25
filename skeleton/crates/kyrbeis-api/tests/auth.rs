// proves API-4.1, API-4.2, API-4.4, API-4.5: writes need the bearer token,
// are refused when none is configured, and reads stay public.
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::router::router;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

const TOKEN: &str = "placeholder-write-token";

fn app(token: Option<&str>) -> Router {
    let cfg = HttpConfig {
        token: token.map(String::from),
        cors_origins: vec![],
        trusted_proxy: false,
        sandbox_proxy_key: None,
    };
    router(Arc::new(MemoryWiring::new()), &cfg)
}

async fn send(app: &Router, method: &str, uri: &str, auth: Option<&str>) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    let body = if method == "POST" {
        req = req.header("content-type", "application/json");
        Body::from(json!({"name": "books"}).to_string())
    } else {
        Body::empty()
    };
    if let Some(a) = auth {
        req = req.header("authorization", a);
    }
    let resp = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn write_without_token_is_401() {
    let app = app(Some(TOKEN));
    let (s, v) = send(&app, "POST", "/ledgers", None).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    assert_eq!(v["error"], "unauthorized");
    let (s, _) = send(&app, "POST", "/ledgers", Some("Basic abc")).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn wrong_token_is_401_and_right_token_writes() {
    let app = app(Some(TOKEN));
    let (s, _) = send(
        &app,
        "POST",
        "/ledgers",
        Some("Bearer placeholder-write-tokeN"),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    // Nothing was written by the refused call: the same create now succeeds.
    let (s, v) = send(&app, "POST", "/ledgers", Some(&format!("Bearer {TOKEN}"))).await;
    assert_eq!(s, StatusCode::CREATED);
    assert!(v["id"].is_string());
}

#[tokio::test]
async fn write_when_token_unset_is_refused() {
    for cfg in [None, Some("")] {
        let app = app(cfg);
        let (s, v) = send(&app, "POST", "/ledgers", Some(&format!("Bearer {TOKEN}"))).await;
        assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(v["error"], "write_disabled");
        let (s, _) = send(&app, "POST", "/ledgers", Some("Bearer ")).await;
        assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    }
}

#[tokio::test]
async fn reads_are_public() {
    for cfg in [None, Some(TOKEN)] {
        let app = app(cfg);
        let (s, _) = send(&app, "GET", "/health", None).await;
        assert_eq!(s, StatusCode::OK);
        let (s, _) = send(&app, "GET", "/openapi.json", None).await;
        assert_eq!(s, StatusCode::OK);
        let (s, _) = send(&app, "GET", "/ledgers/nope/verify", None).await;
        assert_ne!(s, StatusCode::UNAUTHORIZED);
        assert_ne!(s, StatusCode::SERVICE_UNAVAILABLE);
        let (s, _) = send(&app, "GET", "/ledgers/nope/digests", None).await;
        assert_ne!(s, StatusCode::UNAUTHORIZED);
        assert_ne!(s, StatusCode::SERVICE_UNAVAILABLE);
    }
}

/// Findings for the token compare in `src`: `ct_eq` must be present and no
/// code (comments stripped) may use `==` or `!=`.
fn compare_findings(src: &str) -> Vec<String> {
    let mut found = Vec::new();
    let code: Vec<(usize, &str)> = src
        .lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.split("//").next().unwrap_or("")))
        .collect();
    if !code.iter().any(|(_, l)| l.contains("ct_eq")) {
        found.push("ct_eq is missing".to_string());
    }
    for (n, l) in &code {
        if l.contains("==") || l.contains("!=") {
            found.push(format!("line {n}: == or != in code"));
        }
    }
    found
}

// proves H6.1, H6.2
#[test]
fn token_compare_is_constant_time() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/http/auth.rs");
    let src = std::fs::read_to_string(path).expect("read src/http/auth.rs");
    assert_eq!(compare_findings(&src), Vec::<String>::new());

    // Negative cases: the checker can fail.
    let eq = "let ok = hashed == stored;";
    assert_eq!(compare_findings(eq).len(), 2, "flags == and missing ct_eq");
    let ne = "if !hashed.ct_eq(&s) || a != b {}";
    assert_eq!(compare_findings(ne).len(), 1, "flags !=");
    let commented = "let ok = hashed.ct_eq(&s); // not hashed == stored";
    assert!(
        compare_findings(commented).is_empty(),
        "comments are ignored"
    );
}
