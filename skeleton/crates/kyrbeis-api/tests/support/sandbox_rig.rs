//! Rig for the sandbox Postgres tests: the composed backend behind a router
//! with a hand-moved clock, plus pools opened from the two database URLs.
//! The tests skip with a printed notice unless both URLs are set.
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use kyrbeis_api::backend::Backend;
use kyrbeis_api::clock::FakeLoopClock;
use kyrbeis_api::compose;
use kyrbeis_api::config::Config;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::router::router_with_clock;
use serde_json::Value;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tower::ServiceExt;

use kyrbeis_test_support::require_db;

pub const SANDBOX_URL_VAR: &str = "KYRBEIS_SANDBOX_DATABASE_URL";

pub struct SandboxRig {
    pub app: Router,
    pub backend: Arc<dyn Backend>,
    pub clock: FakeLoopClock,
    /// App-role pool on the real (default) schema.
    pub pool: PgPool,
    /// The `sandbox_tamper` login, opened from the Sandbox_Url.
    pub tamper_pool: PgPool,
    _mirror: tempfile::TempDir,
}

/// True when both database URLs are set; otherwise prints a skip notice, or
/// panics when `KYRBEIS_REQUIRE_DB=1`.
pub fn configured() -> bool {
    require_db::env_database_configured(&["DATABASE_URL", SANDBOX_URL_VAR])
}

/// `DATABASE_URL`, read here so the adapters never touch the environment.
pub fn database_url() -> String {
    require_db::database_url()
}
/// A pool of the tamper login, from the Sandbox_Url.
pub async fn tamper_pool() -> PgPool {
    let url = std::env::var(SANDBOX_URL_VAR).expect("sandbox url");
    PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .expect("tamper pool")
}

/// Wires the real backend with the sandbox side on, or prints a skip notice.
pub async fn rig() -> Option<SandboxRig> {
    if !configured() {
        return None;
    }
    let mirror = tempfile::tempdir().expect("mirror dir");
    let dir = mirror.path().to_string_lossy().to_string();
    let cfg = Config::from_lookup(|k| match k {
        "DATABASE_URL" | SANDBOX_URL_VAR => std::env::var(k).ok(),
        "KYRBEIS_MIRROR_DIR" => Some(dir.clone()),
        _ => None,
    })
    .expect("config");
    let backend = compose::build(&cfg).await.expect("compose");
    assert!(backend.sandbox_enabled());
    let clock = FakeLoopClock::new(1_000_000);
    let http = HttpConfig {
        token: Some("placeholder-write-token".into()),
        cors_origins: vec![],
        trusted_proxy: false,
        sandbox_proxy_key: None,
    };
    let app = router_with_clock(backend.clone(), &http, Arc::new(clock.clone()));
    Some(SandboxRig {
        app,
        backend,
        clock,
        pool: kyrbeis_pg::connect(&database_url()).await.expect("pool"),
        tamper_pool: tamper_pool().await,
        _mirror: mirror,
    })
}

/// One call with no token, as a visitor makes it.
pub async fn visit(app: &Router, method: Method, uri: &str) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// `POST /sandbox` and return the new id.
pub async fn new_sandbox(app: &Router) -> String {
    let (status, body) = visit(app, Method::POST, "/sandbox").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["sandbox_ledger_id"].as_str().expect("id").to_string()
}

/// SQLSTATE of a failed query, or `None` when it succeeded.
pub fn sqlstate<T>(result: Result<T, sqlx::Error>) -> Option<String> {
    match result {
        Ok(_) => None,
        Err(sqlx::Error::Database(e)) => e.code().map(|c| c.to_string()),
        Err(e) => panic!("not a database error: {e}"),
    }
}
