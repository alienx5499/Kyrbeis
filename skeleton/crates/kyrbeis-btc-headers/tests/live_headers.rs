//! Live checks against the public Esplora sites. Network only: run with
//! `cargo test -p kyrbeis-btc-headers --features http --test it_http live_headers:: -- --ignored`.
use std::time::Duration;

use kyrbeis_anchoring::app::ports::BitcoinHeaders;
use kyrbeis_btc_headers::dual::DualSourceHeaders;
use kyrbeis_btc_headers::esplora::EsploraSource;
use kyrbeis_btc_headers::hexutil;
use kyrbeis_btc_headers::source::HeaderSource;

const HASH: &str = "000000000000000003e892881a8cdcdc117c06d444057c98b6f04a9ee75a2319";
const ROOT: &str = "007ee445d23ad061af4a36b809501fab1ac4f2d7e7a739817dd0cbb7ec661b8a";

fn defaults() -> [EsploraSource; 2] {
    EsploraSource::defaults(Duration::from_secs(20), 4096).expect("sources")
}

async fn check_one(source: &EsploraSource) {
    let got = source.header(358391).await.expect("ok").expect("some");
    assert_eq!(hexutil::encode(&got.block_hash), HASH);
    assert_eq!(hexutil::encode(&got.merkle_root), ROOT);
}

// proves TST-1.8
#[tokio::test]
#[ignore = "needs the live network; run by hand as the file comment shows"]
async fn mempool_space_serves_block_358391() {
    let [mempool, _] = defaults();
    check_one(&mempool).await;
}

// proves TST-1.8
#[tokio::test]
#[ignore = "needs the live network; run by hand as the file comment shows"]
async fn blockstream_info_serves_block_358391() {
    let [_, blockstream] = defaults();
    check_one(&blockstream).await;
}

// proves TST-1.8
#[tokio::test]
#[ignore = "needs the live network; run by hand as the file comment shows"]
async fn dual_source_agrees_on_block_358391() {
    let [a, b] = defaults();
    let got = DualSourceHeaders::new(a, b)
        .header(358391)
        .await
        .expect("ok")
        .expect("some");
    assert_eq!(hexutil::encode(&got.block_hash), HASH);
    assert_eq!(hexutil::encode(&got.merkle_root), ROOT);
}
