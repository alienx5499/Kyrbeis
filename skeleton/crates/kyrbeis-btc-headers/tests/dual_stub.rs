//! `DualSourceHeaders` over two loopback stubs (HDR-5.1, HDR-5.7, TST-1.4).
#[allow(dead_code)]
use std::time::Duration;

use crate::stub::{Reply, Stub, start};
use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::ports::BitcoinHeaders;
use kyrbeis_btc_headers::dual::DualSourceHeaders;
use kyrbeis_btc_headers::esplora::EsploraSource;
use kyrbeis_btc_headers::header::block_hash;
use kyrbeis_btc_headers::hexutil;

const HEADER_HEX: &str = include_str!("fixtures/block-358391.hex");
const HASH: &str = "000000000000000003e892881a8cdcdc117c06d444057c98b6f04a9ee75a2319";
const ROOT: &str = "007ee445d23ad061af4a36b809501fab1ac4f2d7e7a739817dd0cbb7ec661b8a";

fn source(stub: &Stub) -> EsploraSource {
    EsploraSource::new(stub.url.clone(), Duration::from_millis(2000), 4096).expect("source")
}

fn dual(a: &Stub, b: &Stub) -> DualSourceHeaders<EsploraSource, EsploraSource> {
    DualSourceHeaders::new(source(a), source(b))
}

/// A stub serving one header, named by `hash`.
async fn serving(header_hex: String, hash: String) -> Stub {
    start(move |_, p, _| {
        if p.starts_with("/api/block-height/") {
            Reply::ok(hash.as_bytes().to_vec())
        } else {
            Reply::ok(header_hex.as_bytes().to_vec())
        }
    })
    .await
}

async fn fixture_stub() -> Stub {
    serving(HEADER_HEX.trim().to_owned(), HASH.to_owned()).await
}

async fn missing_stub() -> Stub {
    start(|_, _, _| Reply::status(404)).await
}

/// A second header that passes the proof of work check: the fixture with
/// bits 0x207fffff and a nonce found by trial (about one in two works).
fn mined_header() -> [u8; 80] {
    let mut h: [u8; 80] = hexutil::decode(HEADER_HEX.trim())
        .expect("hex")
        .try_into()
        .expect("80 bytes");
    h[72..76].copy_from_slice(&0x207f_ffffu32.to_le_bytes());
    for nonce in 0u32.. {
        h[76..80].copy_from_slice(&nonce.to_le_bytes());
        if block_hash(&h)[0] <= 0x7f {
            return h;
        }
    }
    unreachable!()
}

async fn mined_stub() -> (Stub, [u8; 32]) {
    let h = mined_header();
    let hash = block_hash(&h);
    let stub = serving(hexutil::encode(&h), hexutil::encode(&hash)).await;
    (stub, hash)
}

// proves HDR-5.1, TST-1.4 (agree)
#[tokio::test]
async fn two_agreeing_sources_give_that_header() {
    let (a, b) = (fixture_stub().await, fixture_stub().await);
    let got = dual(&a, &b)
        .header(358391)
        .await
        .expect("ok")
        .expect("some");
    assert_eq!(hexutil::encode(&got.block_hash), HASH);
    assert_eq!(hexutil::encode(&got.merkle_root), ROOT);
    // HDR-5.1: both stubs were asked.
    assert_eq!(a.hits.lock().unwrap().len(), 2);
    assert_eq!(b.hits.lock().unwrap().len(), 2);
}

// proves HDR-5.1, TST-1.4 (both missing)
#[tokio::test]
async fn both_missing_gives_none() {
    let (a, b) = (missing_stub().await, missing_stub().await);
    assert!(matches!(dual(&a, &b).header(9).await, Ok(None)));
    assert_eq!(a.hits.lock().unwrap().len(), 1);
    assert_eq!(b.hits.lock().unwrap().len(), 1);
}

// proves HDR-5.1, HDR-5.7, TST-1.4 (one missing)
#[tokio::test]
async fn one_missing_is_a_disagreement() {
    let (a, b) = (fixture_stub().await, missing_stub().await);
    let e = dual(&a, &b).header(358391).await.unwrap_err();
    assert_eq!(e, AnchoringError::HeaderDisagreement);
    // The missing source was still asked.
    assert_eq!(b.hits.lock().unwrap().len(), 1);

    let (a, b) = (missing_stub().await, fixture_stub().await);
    let e = dual(&a, &b).header(358391).await.unwrap_err();
    assert_eq!(e, AnchoringError::HeaderDisagreement);
}

// proves HDR-5.1, HDR-5.7, TST-1.4 (different headers)
#[tokio::test]
async fn different_valid_headers_are_a_disagreement() {
    // Same merkle root, different bits and nonce, so a different block hash.
    let (b, other_hash) = mined_stub().await;
    assert_ne!(
        hexutil::encode(&other_hash),
        HASH,
        "test needs a different header"
    );
    let a = fixture_stub().await;
    let e = dual(&a, &b).header(358391).await.unwrap_err();
    assert_eq!(e, AnchoringError::HeaderDisagreement);
}

// proves HDR-5.1, HDR-5.7, TST-1.4 (one erroring)
#[tokio::test]
async fn one_erroring_source_is_a_source_failure() {
    let a = fixture_stub().await;
    let b = start(|_, _, _| Reply::status(500)).await;
    let e = dual(&a, &b).header(358391).await.unwrap_err();
    assert_eq!(e, source_failed("B", "header source status 500"));
    // The healthy source was still asked.
    assert_eq!(a.hits.lock().unwrap().len(), 2);

    let e = dual(&b, &a).header(358391).await.unwrap_err();
    assert_eq!(e, source_failed("A", "header source status 500"));
}

// proves HDR-5.1, HDR-5.7, TST-1.4 (named hash mismatch)
#[tokio::test]
async fn a_header_not_matching_its_named_hash_is_a_source_failure() {
    let a = fixture_stub().await;
    let wrong = format!("11{}", &HASH[2..]);
    let b = serving(HEADER_HEX.trim().to_owned(), wrong).await;
    let e = dual(&a, &b).header(358391).await.unwrap_err();
    assert_eq!(e, source_failed("B", "header hash mismatch"));
}

// proves HDR-5.7
#[tokio::test]
async fn disagreement_and_source_failure_are_distinct_variants() {
    let (a, b) = (fixture_stub().await, missing_stub().await);
    let disagreement = dual(&a, &b).header(1).await.unwrap_err();
    let c = start(|_, _, _| Reply::status(500)).await;
    let failure = dual(&a, &c).header(1).await.unwrap_err();
    assert_eq!(disagreement, AnchoringError::HeaderDisagreement);
    assert_eq!(failure, source_failed("B", "header source status 500"));
    assert_ne!(disagreement, failure);
    for t in [disagreement.to_string(), failure.to_string()] {
        assert!(!t.contains("127.0.0.1") && !t.contains(HASH));
    }
}

fn source_failed(source: &'static str, kind: &str) -> AnchoringError {
    AnchoringError::HeaderSource {
        source,
        kind: kind.to_string(),
    }
}
