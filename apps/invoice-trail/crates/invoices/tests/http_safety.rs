//! Header, secrecy, encoding and timeout tests of the Ledger_Adapter (I13.4, I15.2).
use crate::http_support::common::*;
use crate::http_support::{FakeServer, Reply};
use invoices::adapters::http_port::HttpPort;
use invoices::app::port::{Port, PortError};
use invoices::app::token::Token;
use serde_json::json;
use std::time::Duration;

// proves I13.4
#[tokio::test]
async fn bearer_header_is_on_post_only() {
    let dg = format!("/ledgers/{L}/digests");
    let srv = start(vec![
        s(
            "GET",
            &doc_path(),
            Reply::ok(json!({"version": 0, "seq": 0, "canonical": {"data": {}}})),
        ),
        s("GET", &dg, Reply::ok(json!([]))),
        s(
            "GET",
            &format!("/ledgers/{L}/anchors/{DIGEST}"),
            Reply::error(404, "unknown_anchor"),
        ),
        s(
            "GET",
            &format!("{}/history", doc_path()),
            Reply::ok(json!([])),
        ),
        s(
            "GET",
            &format!("/ledgers/{L}/proofs/inclusion"),
            Reply::error(400, "proof_out_of_range"),
        ),
        s("POST", &dg, Reply::created(json!({"id": "x"}))),
        block_ok(),
    ]);
    let p = port(&srv.base_url);
    let _ = p.read(T, ID).await;
    let _ = p.digests().await;
    let _ = p.anchor(DIGEST).await;
    let _ = p.history(T, ID).await;
    let _ = p.inclusion(0, DIGEST).await;
    p.issue_digest().await.unwrap();
    p.commit(vec![put(T, ID, None)]).await.unwrap();
    let reqs = srv.requests();
    assert_eq!(reqs.len(), 7);
    for r in &reqs {
        match r.method.as_str() {
            "GET" => assert_eq!(r.authorization, None, "GET {} carries no token", r.path),
            _ => assert_eq!(
                r.authorization.as_deref(),
                Some(format!("Bearer {TOKEN}").as_str())
            ),
        }
    }
}

// proves I13.4
#[tokio::test]
async fn token_absent_from_every_error_and_debug() {
    let leaky = Reply::new(
        500,
        json!({"error": "boom", "message": format!("echo {TOKEN}")}),
    );
    let srv = start(vec![
        s("POST", &blocks_path(), leaky.clone()),
        s(
            "POST",
            &format!("/ledgers/{L}/digests"),
            Reply::error(409, "version_conflict"),
        ),
        s("GET", &doc_path(), leaky),
    ]);
    let live = port(&srv.base_url);
    let dead = port(&FakeServer::dead_url());
    let errors = vec![
        live.commit(vec![put(T, ID, None)]).await.unwrap_err(),
        live.issue_digest().await.unwrap_err(),
        live.read(T, ID).await.unwrap_err(),
        dead.commit(vec![put(T, ID, None)]).await.unwrap_err(),
        dead.create_ledger("x").await.unwrap_err(),
        dead.digests().await.unwrap_err(),
    ];
    assert_eq!(errors[3], PortError::Unreachable);
    for e in &errors {
        assert!(!format!("{e:?}").contains(TOKEN), "token in {e:?}");
    }
    for dbg in [format!("{live:?}"), format!("{:?}", Token::new(TOKEN))] {
        assert!(!dbg.contains(TOKEN), "token in Debug: {dbg}");
    }
}

// proves I15.2
#[tokio::test]
async fn path_segments_are_percent_encoded() {
    let srv = start(vec![]);
    let p = HttpPort::new(&srv.base_url, Some(Token::new(TOKEN)), Some("led/1 x"));
    let _ = p.read("a b", "x/y?z#w").await;
    let _ = p.anchor("d/1").await;
    let _ = p.create_table("led/1 x", "t").await;
    let paths: Vec<String> = srv.requests().into_iter().map(|r| r.path).collect();
    assert_eq!(
        paths[0],
        "/ledgers/led%2F1%20x/documents/a%20b/x%2Fy%3Fz%23w"
    );
    assert_eq!(paths[1], "/ledgers/led%2F1%20x/anchors/d%2F1");
    assert_eq!(paths[2], "/ledgers/led%2F1%20x/tables");
}

// proves I15.2: a server that never answers is cut off at 30 s, not before, not never.
#[tokio::test(start_paused = true)]
async fn request_times_out_after_30_seconds() {
    let srv = start(vec![s("GET", &doc_path(), Reply::stall())]);
    let p = port(&srv.base_url);
    let started = tokio::time::Instant::now();
    let r = tokio::time::timeout(Duration::from_secs(40), p.read(T, ID))
        .await
        .expect("adapter must give up on its own within 40 s");
    assert_eq!(r.unwrap_err(), PortError::Unreachable);
    let waited = started.elapsed();
    assert!(
        waited >= Duration::from_secs(30),
        "gave up after {waited:?}"
    );
    assert!(waited < Duration::from_secs(31), "gave up after {waited:?}");
}
