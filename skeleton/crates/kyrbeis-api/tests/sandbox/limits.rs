// Rate limit and expiry tests for the sandbox. Postgres tests skip with a
// printed notice unless both database URLs are set.
use super::counting::Counting;
use crate::support::sandbox_rig::{database_url, rig};
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use kyrbeis_api::clock::FakeSandboxClock;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::ids::UuidIds;
use kyrbeis_api::router::router_with_clock;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_pg::sandbox::{
    PgSandboxRegistry, PgTamperer, SandboxDigests, SandboxJournal, connect_sandbox_schema,
};
use kyrbeis_sandbox::app::ports::SandboxRegistry;
use kyrbeis_sandbox::app::{create_sandbox, purge_expired_sandboxes};
use serde_json::Value;
use std::sync::Arc;
use tower::ServiceExt;

async fn post_from(app: &Router, ip: &str) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(Method::POST)
        .uri("/sandbox")
        .header("true-client-ip", ip)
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

// proves S6.1, S6.2, S6.3, S6.4
#[tokio::test]
async fn sandbox_rate_limit_allows_five_then_429() {
    let Some(rig) = rig().await else { return };
    let counting = Arc::new(Counting::new(rig.backend.clone()));
    // The test rotates `true-client-ip`, which only a trusted proxy may set (H5.2).
    let http = HttpConfig {
        trusted_proxy: true,
        ..HttpConfig::default()
    };
    let app = router_with_clock(counting.clone(), &http, Arc::new(rig.clock.clone()));
    let (a, b) = ("203.0.113.7", "203.0.113.8");
    for _ in 0..5 {
        let (status, body) = post_from(&app, a).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    assert_eq!(counting.count(), 5);
    let (status, body) = post_from(&app, a).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"], "sandbox_rate_limited");
    assert_eq!(counting.count(), 5);
    assert_eq!(post_from(&app, b).await.0, StatusCode::OK);
    assert_eq!(counting.count(), 6);
    rig.clock.advance(3601);
    assert_eq!(post_from(&app, a).await.0, StatusCode::OK);
    assert_eq!(counting.count(), 7);
}

// proves S7.1, S7.2, S7.3
#[tokio::test]
async fn sandbox_expired_ledgers_are_removed() {
    let Some(_rig) = rig().await else { return };
    let pool = connect_sandbox_schema(&database_url())
        .await
        .expect("schema pool");
    let registry = PgSandboxRegistry::new(pool.clone());
    let clock = FakeSandboxClock::new(1_000_000);
    let mut ids: Vec<LedgerId> = (0..101)
        .map(|i| LedgerId::new(format!("sandbox-expiry-{}-{i}", uuid_tag())))
        .collect();
    for id in &ids {
        registry.record(id, 1_000_000).await.expect("record");
    }
    let tamper = PgTamperer::new(crate::support::sandbox_rig::tamper_pool().await);
    let real = create_sandbox(
        &SandboxJournal::new(pool.clone()),
        &SandboxDigests::new(pool.clone()),
        &UuidIds,
        &clock,
        &registry,
        &tamper,
    )
    .await
    .expect("real sandbox");
    ids.push(real.clone());
    let left = || async {
        let strs: Vec<String> = ids.iter().map(|i| i.as_str().to_string()).collect();
        let n: i64 =
            sqlx::query_scalar("SELECT count(*) FROM sandbox.sandboxes WHERE ledger_id = ANY($1)")
                .bind(&strs)
                .fetch_one(&pool)
                .await
                .unwrap();
        n
    };
    assert_eq!(left().await, 102);
    clock.advance(86_399);
    purge_expired_sandboxes(&registry, &clock).await.unwrap();
    assert_eq!(left().await, 102);
    clock.advance(2);
    purge_expired_sandboxes(&registry, &clock).await.unwrap();
    assert_eq!(left().await, 2);
    purge_expired_sandboxes(&registry, &clock).await.unwrap();
    assert_eq!(left().await, 0);
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sandbox.revisions WHERE ledger_id = $1")
            .bind(real.as_str())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(rows, 0);
}

fn uuid_tag() -> String {
    use kyrbeis_ledger::IdGenerator;
    UuidIds.ledger_id().as_str().to_string()
}
