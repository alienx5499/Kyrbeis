//! Esplora source against a loopback stub (HDR-4.2 to HDR-4.8).
mod stub;

use std::time::Duration;

use kyrbeis_btc_headers::esplora::{DEFAULT_BASES, EsploraSource};
use kyrbeis_btc_headers::hexutil;
use kyrbeis_btc_headers::source::HeaderSource;
use kyrbeis_ledger::AppError;
use stub::{Reply, dead_url, start};

const HEADER_HEX: &str = include_str!("fixtures/block-358391.hex");
const HASH: &str = "000000000000000003e892881a8cdcdc117c06d444057c98b6f04a9ee75a2319";
const ROOT: &str = "007ee445d23ad061af4a36b809501fab1ac4f2d7e7a739817dd0cbb7ec661b8a";
const BODY_MARK: &str = "secretbodymark";

fn source(base: String, timeout_ms: u64, max: usize) -> EsploraSource {
    EsploraSource::new(base, Duration::from_millis(timeout_ms), max).expect("source")
}

fn reply_for(path: &str, header: &str, hash: &str) -> Reply {
    if path.starts_with("/api/block-height/") {
        Reply::ok(hash.as_bytes().to_vec())
    } else {
        Reply::ok(header.as_bytes().to_vec())
    }
}

fn text(e: AppError) -> String {
    match e {
        AppError::Store(s) => s,
        other => panic!("unexpected error kind: {other:?}"),
    }
}

// proves HDR-4.2, HDR-4.4
#[tokio::test]
async fn requests_both_paths_and_returns_the_header() {
    let header = HEADER_HEX.trim().to_owned();
    let stub = start(move |_, p, _| reply_for(p, &header, &format!("{HASH}\n"))).await;
    let got = source(stub.url.clone(), 2000, 4096)
        .header(358391)
        .await
        .expect("ok")
        .expect("some");
    assert_eq!(hexutil::encode(&got.block_hash), HASH);
    assert_eq!(hexutil::encode(&got.merkle_root), ROOT);
    assert_eq!(
        *stub.hits.lock().unwrap(),
        vec![
            "GET /api/block-height/358391".to_owned(),
            format!("GET /api/block/{HASH}/header"),
        ]
    );
    let heads = stub.heads.lock().unwrap();
    assert_eq!(heads.len(), 2);
    assert!(heads[0].starts_with("GET /api/block-height/358391 HTTP/1.1\r\n"));
}

// proves HDR-4.3
#[tokio::test]
async fn a_404_on_the_height_gives_none() {
    let stub = start(|_, _, _| Reply::status(404)).await;
    let got = source(stub.url.clone(), 2000, 4096).header(9).await;
    assert!(matches!(got, Ok(None)));
    assert_eq!(stub.hits.lock().unwrap().len(), 1);
}

// proves HDR-4.7
#[tokio::test]
async fn a_status_other_than_200_or_404_is_an_error() {
    let stub = start(|_, _, _| Reply::status(500)).await;
    let e = source(stub.url.clone(), 2000, 4096)
        .header(1)
        .await
        .unwrap_err();
    assert_eq!(text(e), "header source status");
}

// proves HDR-4.7
#[tokio::test]
async fn a_404_on_the_header_path_is_an_error() {
    let stub = start(|_, p, _| {
        if p.starts_with("/api/block-height/") {
            Reply::ok(HASH.as_bytes().to_vec())
        } else {
            Reply::status(404)
        }
    })
    .await;
    let e = source(stub.url.clone(), 2000, 4096)
        .header(1)
        .await
        .unwrap_err();
    assert_eq!(text(e), "header source status");
}

// proves HDR-4.7
#[tokio::test]
async fn bad_hex_in_the_hash_or_header_is_an_error() {
    let stub = start(|_, p, _| reply_for(p, HEADER_HEX.trim(), "zz")).await;
    let e = source(stub.url.clone(), 2000, 4096)
        .header(1)
        .await
        .unwrap_err();
    assert_eq!(text(e), "header source bad hex");

    let bad_header = "Z".repeat(160);
    let stub = start(move |_, p, _| reply_for(p, &bad_header, HASH)).await;
    let e = source(stub.url.clone(), 2000, 4096)
        .header(1)
        .await
        .unwrap_err();
    assert_eq!(text(e), "header source bad hex");
}

// proves HDR-4.7
#[tokio::test]
async fn invalid_utf8_is_a_bad_text_error() {
    let stub = start(|_, _, _| Reply::ok(vec![0xff, 0xfe, 0xfd])).await;
    let e = source(stub.url.clone(), 2000, 4096)
        .header(1)
        .await
        .unwrap_err();
    assert_eq!(text(e), "header source bad text");
}

// proves HDR-4.7
#[tokio::test]
async fn a_wrong_length_hash_or_header_is_an_error() {
    let stub = start(|_, p, _| reply_for(p, HEADER_HEX.trim(), "abcd")).await;
    let e = source(stub.url.clone(), 2000, 4096)
        .header(1)
        .await
        .unwrap_err();
    assert_eq!(text(e), "header bad length");

    let short = HEADER_HEX.trim()[..158].to_owned();
    let stub = start(move |_, p, _| reply_for(p, &short, HASH)).await;
    let e = source(stub.url.clone(), 2000, 4096)
        .header(1)
        .await
        .unwrap_err();
    assert_eq!(text(e), "header bad length");
}

// proves HDR-4.4
#[tokio::test]
async fn a_header_that_does_not_match_the_named_hash_is_refused() {
    let other = format!("{}{}", "11", &HASH[2..]);
    let stub = start(move |_, p, _| reply_for(p, HEADER_HEX.trim(), &other)).await;
    let e = source(stub.url.clone(), 2000, 4096)
        .header(1)
        .await
        .unwrap_err();
    assert_eq!(text(e), "header hash mismatch");
}

// proves HDR-4.6
#[tokio::test]
async fn a_response_above_the_cap_is_oversize() {
    let stub = start(|_, _, _| Reply::ok(vec![b'a'; 1000])).await;
    let e = source(stub.url.clone(), 2000, 100)
        .header(1)
        .await
        .unwrap_err();
    assert_eq!(text(e), "header source oversize");
}

// proves HDR-4.6
#[tokio::test]
async fn a_slow_answer_times_out() {
    let stub = start(|_, _, _| Reply {
        status: 200,
        body: HASH.as_bytes().to_vec(),
        delay_ms: 1500,
    })
    .await;
    let e = source(stub.url.clone(), 100, 4096)
        .header(1)
        .await
        .unwrap_err();
    assert_eq!(text(e), "header source timeout");
}

// proves HDR-4.8
#[tokio::test]
async fn a_dead_server_is_a_transport_error_without_the_url() {
    let url = dead_url().await;
    let e = source(url.clone(), 1000, 4096).header(1).await.unwrap_err();
    let t = text(e);
    assert_eq!(t, "header source transport");
    assert!(!t.contains("127.0.0.1") && !t.contains(&url));
}

// proves HDR-4.8
#[tokio::test]
async fn error_text_holds_no_url_or_body() {
    let stub = start(|_, _, _| Reply {
        status: 500,
        body: BODY_MARK.as_bytes().to_vec(),
        delay_ms: 0,
    })
    .await;
    let e = source(stub.url.clone(), 2000, 4096)
        .header(1)
        .await
        .unwrap_err();
    let t = text(e);
    assert!(!t.contains(BODY_MARK) && !t.contains("127.0.0.1") && !t.contains(&stub.url));
}

// proves HDR-4.5
#[tokio::test]
async fn defaults_name_the_two_public_bases() {
    assert_eq!(
        DEFAULT_BASES,
        ["https://mempool.space", "https://blockstream.info"]
    );
    assert!(EsploraSource::defaults(Duration::from_secs(1), 1024).is_ok());
}

// proves HDR-4.5
#[tokio::test]
async fn a_trailing_slash_on_the_base_is_ignored() {
    let stub = start(|_, _, _| Reply::status(404)).await;
    let s = source(format!("{}/", stub.url), 2000, 4096);
    assert!(matches!(s.header(5).await, Ok(None)));
    assert_eq!(
        *stub.hits.lock().unwrap(),
        vec!["GET /api/block-height/5".to_owned()]
    );
}
