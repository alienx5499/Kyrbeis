//! Loopback contents API tests for `GitMirror`.
//! proves MIR-5.1, MIR-5.2, MIR-5.5, MIR-5.6, MIR-5.7, TST-1.7

use std::time::Duration;

use crate::common::entry;
use crate::stub::{Reply, Stub};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_ledger::AppError;
use kyrbeis_mirror::codec::encode_line;
use kyrbeis_mirror::git::GitMirror;
use kyrbeis_mirror::git_config::GitConfig;

pub(crate) const TOKEN: &str = "fake-token-7f3a9c1e-not-real";
pub(crate) const LINE: &str = "/repos/o/r/contents/led.jsonl";
pub(crate) const OTS1: &str = "/repos/o/r/contents/led/1.ots";

pub(crate) fn mirror(url: &str, timeout_ms: u64, max: usize) -> GitMirror {
    let cfg = GitConfig::new("o/r".into(), TOKEN.into(), url.into()).unwrap();
    GitMirror::new(cfg, Duration::from_millis(timeout_ms), max).unwrap()
}

pub(crate) fn contents(sha: &str, text: &[u8]) -> Reply {
    // GitHub wraps base64 in newlines.
    let b64 = STANDARD.encode(text);
    let wrapped: Vec<String> = b64
        .as_bytes()
        .chunks(20)
        .map(|c| String::from_utf8_lossy(c).into())
        .collect();
    let body = serde_json::json!({ "sha": sha, "content": wrapped.join("\n") });
    Reply::ok(body.to_string().into_bytes())
}

fn put_ok() -> Reply {
    Reply::ok(b"{}".to_vec())
}

/// Stub holding `existing` as the line file (sha `stubsha1`); PUT succeeds.
async fn stub_with(existing: Option<String>) -> Stub {
    crate::stub::start(move |m, p, _| match (m, p) {
        ("GET", LINE) => existing
            .as_ref()
            .map_or(Reply::status(404), |t| contents("stubsha1", t.as_bytes())),
        ("GET", _) => Reply::status(404),
        _ => put_ok(),
    })
    .await
}

pub(crate) fn line_file(es: &[MirrorEntry]) -> String {
    es.iter().map(|e| format!("{}\n", encode_line(e))).collect()
}

fn put_bodies(s: &Stub) -> Vec<serde_json::Value> {
    let hits = s.hits.lock().unwrap().clone();
    let bodies = s.bodies.lock().unwrap().clone();
    hits.iter()
        .zip(bodies)
        .filter(|(h, _)| h.starts_with("PUT"))
        .map(|(_, b)| serde_json::from_slice(&b).unwrap())
        .collect()
}

fn decoded(v: &serde_json::Value) -> Vec<u8> {
    STANDARD.decode(v["content"].as_str().unwrap()).unwrap()
}

fn texts(e: &AppError) -> [String; 2] {
    [format!("{e:?}"), format!("{e}")]
}

fn assert_clean(e: &AppError, s: &Stub) {
    for t in texts(e) {
        assert!(!t.contains(TOKEN), "{t}");
        assert!(!t.contains(&s.url), "{t}");
        assert!(!t.contains("127.0.0.1"), "{t}");
    }
}

#[tokio::test]
async fn first_write_has_no_sha() {
    let s = stub_with(None).await;
    let e = entry("led", 1, 1, None);
    mirror(&s.url, 2000, 100_000).publish(&e).await.unwrap();
    assert_eq!(
        *s.hits.lock().unwrap(),
        [format!("GET {LINE}"), format!("PUT {LINE}")]
    );
    let puts = put_bodies(&s);
    assert!(puts[0].get("sha").is_none());
    assert_eq!(puts[0]["message"], "mirror: append 1");
    assert_eq!(decoded(&puts[0]), line_file(&[e]).into_bytes());
}

#[tokio::test]
async fn second_write_carries_the_stub_sha_and_old_text() {
    let first = entry("led", 1, 1, None);
    let second = entry("led", 2, 2, None);
    let s = stub_with(Some(line_file(std::slice::from_ref(&first)))).await;
    mirror(&s.url, 2000, 100_000)
        .publish(&second)
        .await
        .unwrap();
    let puts = put_bodies(&s);
    assert_eq!(puts.len(), 1);
    assert_eq!(puts[0]["sha"], "stubsha1");
    assert_eq!(puts[0]["message"], "mirror: append 2");
    assert_eq!(decoded(&puts[0]), line_file(&[first, second]).into_bytes());
}

#[tokio::test]
async fn append_with_proof_puts_proof_before_line() {
    let s = stub_with(None).await;
    let e = entry("led", 1, 1, Some(vec![0, 1, 2, 255]));
    mirror(&s.url, 2000, 100_000).publish(&e).await.unwrap();
    let hits = s.hits.lock().unwrap().clone();
    assert_eq!(
        hits,
        [
            format!("GET {LINE}"),
            format!("GET {OTS1}"),
            format!("PUT {OTS1}"),
            format!("PUT {LINE}")
        ]
    );
    let puts = put_bodies(&s);
    assert_eq!(decoded(&puts[0]), vec![0, 1, 2, 255]);
    assert!(puts[0].get("sha").is_none());
}

#[tokio::test]
async fn add_proof_updates_only_the_proof_file_with_its_sha() {
    let bare = entry("led", 1, 1, None);
    let existing = line_file(std::slice::from_ref(&bare));
    let s = crate::stub::start(move |m, p, _| match (m, p) {
        ("GET", LINE) => contents("stubsha1", existing.as_bytes()),
        ("GET", OTS1) => Reply::status(404),
        _ => put_ok(),
    })
    .await;
    let with = entry("led", 1, 1, Some(vec![9, 9]));
    mirror(&s.url, 2000, 100_000).publish(&with).await.unwrap();
    let puts = put_bodies(&s);
    assert_eq!(puts.len(), 1);
    assert_eq!(puts[0]["message"], "mirror: proof 1");
    assert_eq!(decoded(&puts[0]), vec![9, 9]);
}

#[tokio::test]
async fn orphan_proof_file_is_overwritten_with_its_sha() {
    let s = crate::stub::start(|m, p, _| match (m, p) {
        ("GET", OTS1) => contents("otssha", &[1, 2]),
        ("GET", _) => Reply::status(404),
        _ => put_ok(),
    })
    .await;
    mirror(&s.url, 2000, 100_000)
        .publish(&entry("led", 1, 1, Some(vec![5])))
        .await
        .unwrap();
    let puts = put_bodies(&s);
    assert_eq!(puts[0]["sha"], "otssha");
    assert_eq!(decoded(&puts[0]), vec![5]);
    assert!(puts[1].get("sha").is_none());
}

#[tokio::test]
async fn refused_publish_makes_no_put() {
    let existing = line_file(&[entry("led", 5, 1, None)]);
    let s = stub_with(Some(existing)).await;
    let m = mirror(&s.url, 2000, 100_000);
    m.publish(&entry("led", 3, 1, None)).await.unwrap_err(); // stale
    m.publish(&entry("led", 5, 2, None)).await.unwrap_err(); // conflicting
    assert!(s.hits.lock().unwrap().iter().all(|h| h.starts_with("GET")));
}

#[tokio::test]
async fn token_is_only_in_the_authorization_header() {
    let s = stub_with(None).await;
    mirror(&s.url, 2000, 100_000)
        .publish(&entry("led", 1, 1, Some(vec![1])))
        .await
        .unwrap();
    let heads = s.heads.lock().unwrap().clone();
    assert!(heads.len() >= 3);
    for h in &heads {
        assert_eq!(h.matches(TOKEN).count(), 1, "{h}");
        let auth = h
            .lines()
            .find(|l| l.to_ascii_lowercase().starts_with("authorization:"))
            .unwrap();
        assert!(auth.ends_with(&format!("Bearer {TOKEN}")), "{auth}");
        assert!(h.to_ascii_lowercase().contains("user-agent:"));
        assert!(
            h.to_ascii_lowercase()
                .contains("accept: application/vnd.github")
        );
    }
    for b in s.bodies.lock().unwrap().iter() {
        assert!(!String::from_utf8_lossy(b).contains(TOKEN));
    }
}

#[tokio::test]
async fn entries_reads_lines_and_proofs() {
    let a = entry("led", 1, 1, Some(vec![7]));
    let b = entry("led", 2, 2, None);
    let existing = line_file(&[a.clone(), b.clone()]);
    let s = crate::stub::start(move |m, p, _| match (m, p) {
        ("GET", LINE) => contents("s", existing.as_bytes()),
        ("GET", OTS1) => contents("o", &[7]),
        _ => Reply::status(404),
    })
    .await;
    let got = mirror(&s.url, 2000, 100_000)
        .entries(&a.ledger)
        .await
        .unwrap();
    assert_eq!(got, [a, b]);
}

#[tokio::test]
async fn http_failures_are_fixed_text_without_token_or_url() {
    for (get, put) in [(500, 200), (404, 404), (404, 409), (404, 422), (401, 200)] {
        let s =
            crate::stub::start(move |m, _, _| Reply::status(if m == "GET" { get } else { put }))
                .await;
        let e = mirror(&s.url, 2000, 100_000)
            .publish(&entry("led", 1, 1, None))
            .await
            .unwrap_err();
        assert!(matches!(&e, AppError::Store(t) if t == "mirror http failed"));
        assert_clean(&e, &s);
    }
}

#[tokio::test]
async fn oversize_response_is_refused() {
    let s = crate::stub::start(|_, _, _| Reply::ok(vec![b'x'; 5000])).await;
    let e = mirror(&s.url, 2000, 100)
        .publish(&entry("led", 1, 1, None))
        .await
        .unwrap_err();
    assert!(matches!(&e, AppError::Store(t) if t == "mirror response too large"));
    assert_clean(&e, &s);
}

#[tokio::test]
async fn slow_server_times_out() {
    let s = crate::stub::start(|_, _, _| Reply {
        status: 200,
        body: b"{}".to_vec(),
        delay_ms: 1500,
        etag: None,
    })
    .await;
    let e = mirror(&s.url, 200, 100_000)
        .publish(&entry("led", 1, 1, None))
        .await
        .unwrap_err();
    assert!(matches!(&e, AppError::Store(t) if t == "mirror request timed out"));
    assert_clean(&e, &s);
}

#[tokio::test]
async fn unreachable_server_error_has_no_url() {
    let url = crate::stub::dead_url().await;
    let e = mirror(&url, 2000, 100_000)
        .publish(&entry("led", 1, 1, None))
        .await
        .unwrap_err();
    for t in texts(&e) {
        assert!(!t.contains(TOKEN) && !t.contains("127.0.0.1"), "{t}");
    }
}
