//! Fixture_Block through two stubs and `DualSourceHeaders` into anchoring
//! `upgrade` with the real `confirmed.ots` (TST-1.5).
#[allow(dead_code)]
mod stub;

use std::collections::BTreeMap;
use std::time::Duration;

use kyrbeis_anchoring::app::ports::BitcoinHeaders;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_anchoring::domain::upgrade::{UpgradeResult, upgrade};
use kyrbeis_btc_headers::dual::DualSourceHeaders;
use kyrbeis_btc_headers::esplora::EsploraSource;
use kyrbeis_btc_headers::hexutil;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use stub::{Reply, Stub, start};

const HEADER_HEX: &str = include_str!("fixtures/block-358391.hex");
const HASH: &str = "000000000000000003e892881a8cdcdc117c06d444057c98b6f04a9ee75a2319";
const HEIGHT: u64 = 358391;

/// The proof is read by path; this crate does not depend on `kyrbeis-ots`.
const PROOF_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../kyrbeis-ots/tests/fixtures/confirmed.ots"
);

async fn block_stub() -> Stub {
    let hash = HASH.to_owned();
    let header = HEADER_HEX.trim().to_owned();
    start(move |_, p, _| {
        if p.starts_with("/api/block-height/") {
            Reply::ok(hash.as_bytes().to_vec())
        } else {
            Reply::ok(header.as_bytes().to_vec())
        }
    })
    .await
}

fn source(stub: &Stub) -> EsploraSource {
    EsploraSource::new(stub.url.clone(), Duration::from_millis(2000), 4096).expect("source")
}

/// The detached proof starts with a 31 byte magic, a version byte, a hash
/// operation byte and then the 32 byte stamped digest.
fn stamped_digest(proof: &[u8]) -> [u8; 32] {
    assert_eq!(&proof[1..15], b"OpenTimestamps");
    assert_eq!(proof[32], 0x08, "sha256 file hash operation");
    proof[33..65].try_into().expect("32 bytes")
}

fn pending(root: [u8; 32]) -> Anchor {
    Anchor {
        digest_id: DigestId::new("d-1".to_string()),
        ledger: LedgerId::new("acme".to_string()),
        root,
        state: AnchorState::Pending { receipts: vec![] },
        version: 1,
        attempts: 0,
        requested_at: 1_000,
        submitted_at: Some(2_000),
        last_error: None,
    }
}

// proves TST-1.5
#[tokio::test]
async fn fixture_block_through_two_stubs_confirms_the_anchor_at_358391() {
    let proof_bytes = std::fs::read(PROOF_PATH).expect("confirmed.ots fixture");
    let root = stamped_digest(&proof_bytes);
    let (a, b) = (block_stub().await, block_stub().await);
    let dual = DualSourceHeaders::new(source(&a), source(&b));

    let header = dual.header(HEIGHT).await.expect("ok").expect("some");
    assert_eq!(hexutil::encode(&header.block_hash), HASH);
    let headers = BTreeMap::from([(HEIGHT, header)]);

    let anchor = pending(root);
    let (next, _event) = upgrade(&anchor, UpgradeResult { root, proof_bytes }, &headers)
        .expect("upgrade accepts the dual-sourced header");

    match next.state {
        AnchorState::Confirmed {
            bitcoin_height,
            bitcoin_block_hash,
            ..
        } => {
            assert_eq!(bitcoin_height, HEIGHT);
            assert_eq!(hexutil::encode(&bitcoin_block_hash), HASH);
        }
        other => panic!("expected Confirmed, got {other:?}"),
    }
    assert_eq!(next.version, anchor.version + 1);
}
