// Sandbox over HTTP on the memory sandbox backend: no Postgres, always runs.
// proves H5.2, H5.4, H5.5, H5.7
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use kyrbeis_anchoring::app::mirror::Mirror;
use kyrbeis_anchoring::app::ports::{AnchorOutbox, AnchorStore};
use kyrbeis_api::backend::{Backend, LedgerReads, LedgerWrites, LoopPasses, SandboxOps};
use kyrbeis_api::clock::FakeLoopClock;
use kyrbeis_api::http::state::HttpConfig;
use kyrbeis_api::memory_sandbox::MemorySandbox;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_api::requests::BlockRequest;
use kyrbeis_api::router::router_with_clock;
use kyrbeis_api::sandbox_routed::RoutedBackend;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_ledger::{DigestStore, JournalStore};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::sync::Arc;
use tower::ServiceExt;

fn app(backend: Arc<dyn Backend>, trusted_proxy: bool) -> Router {
    let http = HttpConfig {
        trusted_proxy,
        ..HttpConfig::default()
    };
    router_with_clock(backend, &http, Arc::new(FakeLoopClock::new(1_000_000)))
}

const PROXY_KEY: &str = "proxy-key-0123456789abcdef-0123456";

fn proxied_app() -> Router {
    let http = HttpConfig {
        sandbox_proxy_key: Some(PROXY_KEY.into()),
        ..HttpConfig::default()
    };
    router_with_clock(
        MemoryWiring::with_sandbox(),
        &http,
        Arc::new(FakeLoopClock::new(1_000_000)),
    )
}

/// `POST /sandbox` with the two proxy headers.
async fn post_proxied(app: &Router, key: &str, ip: &str) -> StatusCode {
    let req = Request::builder()
        .method(Method::POST)
        .uri("/sandbox")
        .header("x-kyrbeis-proxy-key", key)
        .header("x-kyrbeis-client-ip", ip)
        .body(Body::empty())
        .unwrap();
    app.clone().oneshot(req).await.unwrap().status()
}

/// `POST /sandbox`, with a `true-client-ip` header when `ip` is given.
async fn post(app: &Router, ip: Option<&str>) -> (StatusCode, Value) {
    let mut req = Request::builder().method(Method::POST).uri("/sandbox");
    if let Some(ip) = ip {
        req = req.header("true-client-ip", ip);
    }
    let resp = app
        .clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn sandbox_http_rate_limit_without_postgres() {
    let app = app(MemoryWiring::with_sandbox(), false);
    for _ in 0..5 {
        let (status, body) = post(&app, None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(
            body["sandbox_ledger_id"]
                .as_str()
                .unwrap()
                .starts_with("sandbox-")
        );
    }
    let (status, body) = post(&app, None).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"], "sandbox_rate_limited");
}

#[tokio::test]
async fn sandbox_spoofed_client_ip_header_cannot_bypass_limit() {
    // Not trusted: the header is ignored, so rotating it is one address.
    let app_plain = app(MemoryWiring::with_sandbox(), false);
    let mut made = BTreeSet::new();
    for i in 0..8 {
        let ip = format!("203.0.113.{}", i + 1);
        let (status, body) = post(&app_plain, Some(&ip)).await;
        if status == StatusCode::OK {
            made.insert(body["sandbox_ledger_id"].as_str().unwrap().to_string());
        } else {
            assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
            assert_eq!(body["error"], "sandbox_rate_limited");
        }
    }
    assert_eq!(made.len(), 5, "rotating the header yielded {made:?}");

    // Trusted: each distinct header address has its own five, and one
    // header address is still capped at five.
    let app_trusted = app(MemoryWiring::with_sandbox(), true);
    for i in 0..6 {
        let ip = format!("198.51.100.{}", i + 1);
        assert_eq!(post(&app_trusted, Some(&ip)).await.0, StatusCode::OK);
    }
    for _ in 0..5 {
        assert_eq!(
            post(&app_trusted, Some("192.0.2.1")).await.0,
            StatusCode::OK
        );
    }
    let (status, body) = post(&app_trusted, Some("192.0.2.1")).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"], "sandbox_rate_limited");
}

#[tokio::test]
async fn proxy_with_the_key_gives_each_visitor_their_own_limit() {
    let app = proxied_app();
    for i in 0..6 {
        let ip = format!("198.51.100.{}", i + 1);
        assert_eq!(post_proxied(&app, PROXY_KEY, &ip).await, StatusCode::OK);
    }
    for _ in 0..5 {
        assert_eq!(
            post_proxied(&app, PROXY_KEY, "2001:db8::1").await,
            StatusCode::OK
        );
    }
    assert_eq!(
        post_proxied(&app, PROXY_KEY, "2001:db8::1").await,
        StatusCode::TOO_MANY_REQUESTS
    );
}

#[tokio::test]
async fn proxy_headers_without_the_key_cannot_bypass_limit() {
    let app = proxied_app();
    let wrong = "proxy-key-0123456789abcdef-0123457";
    let mut statuses = Vec::new();
    for i in 0..8 {
        let ip = format!("203.0.113.{}", i + 1);
        statuses.push(post_proxied(&app, wrong, &ip).await);
    }
    let ok = statuses.iter().filter(|s| **s == StatusCode::OK).count();
    assert_eq!(ok, 5, "rotating the address with a wrong key: {statuses:?}");
    assert!(
        statuses[5..]
            .iter()
            .all(|s| *s == StatusCode::TOO_MANY_REQUESTS)
    );
}

#[test]
fn http_config_debug_redacts_the_proxy_key() {
    let http = HttpConfig {
        sandbox_proxy_key: Some(PROXY_KEY.into()),
        ..HttpConfig::default()
    };
    let shown = format!("{http:?}");
    assert!(!shown.contains(PROXY_KEY));
    assert!(shown.contains("[redacted]"));
}

fn block() -> BlockRequest {
    serde_json::from_value(json!({"writes": [{
        "table": "invoices",
        "document_id": "00000000-0000-4000-8000-000000000001",
        "op": "put",
        "data": {"n": 1},
        "actor": "tester",
        "reason": "r"
    }]}))
    .expect("block request")
}

#[tokio::test]
async fn sandbox_is_not_anchored_after_real_digest_and_anchor_pass() {
    let real = Arc::new(MemoryWiring::new());
    let routed = Arc::new(RoutedBackend::new(
        real.clone(),
        Arc::new(MemorySandbox::new()),
    ));
    let sandbox_id: LedgerId = routed.create_sandbox().await.expect("sandbox");
    // A real ledger with a write, so both passes have real work to do.
    let ledger = routed.create_ledger("books".into()).await.expect("ledger");
    routed
        .create_table(&ledger, "invoices".into())
        .await
        .expect("table");
    routed.commit_block(&ledger, block()).await.expect("block");

    let issued = routed.digest_pass().await.expect("digest pass");
    assert_eq!(issued.len(), 1, "the pass digests the real ledger only");
    for (id, digest) in routed.list_digests(&ledger).await.expect("digests") {
        real.outbox.push(&ledger, &id, &digest);
    }
    routed.anchor_pass().await.expect("anchor pass");

    let anchors = real.anchors.list_pending(1000).await.expect("pending");
    assert!(anchors.iter().all(|a| a.ledger != sandbox_id));
    let work = real.outbox.poll(1000).await.expect("outbox");
    assert!(work.iter().all(|w| w.ledger != sandbox_id));
    assert!(real.journal.load_tip(&sandbox_id).await.is_err());
    let real_ids = real.ledger_ids().await.expect("ledger ids");
    assert!(real_ids.iter().all(|l| *l != sandbox_id));
    let real_digests = DigestStore::list(&real.digests, &sandbox_id).await;
    assert!(real_digests.unwrap_or_default().is_empty());
    let mirrored = real.mirror.entries(&sandbox_id).await.unwrap_or_default();
    assert!(mirrored.is_empty());
    assert!(
        routed
            .list_digests(&sandbox_id)
            .await
            .expect("sandbox digests")
            .len()
            == 1
    );
}
