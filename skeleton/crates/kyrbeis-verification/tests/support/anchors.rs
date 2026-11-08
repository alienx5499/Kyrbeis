//! Fixtures for anchor tests: the real OpenTimestamps proof and Bitcoin header.
#![allow(dead_code)]
use std::fs;
use std::path::PathBuf;

use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::{AnchorState, BlockHeader};
use kyrbeis_btc_headers::{header, hexutil};
use kyrbeis_ledger::Hash;
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionSeq};
use kyrbeis_verification::domain::{HeaderOutcome, VerificationInputs};

use super::{id, inputs};

pub const HEIGHT: u64 = 358391;

fn crates(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(rel)
}

pub fn proof_bytes() -> Vec<u8> {
    fs::read(crates("kyrbeis-ots/tests/fixtures/confirmed.ots")).expect("confirmed.ots")
}

/// The root the real proof stamps.
pub fn proof_root() -> Hash {
    kyrbeis_ots::parse::parse(&proof_bytes())
        .expect("parses")
        .digest
}

pub fn real_header() -> BlockHeader {
    let hex = fs::read_to_string(crates(
        "kyrbeis-btc-headers/tests/fixtures/block-358391.hex",
    ))
    .expect("block fixture");
    let raw: [u8; 80] = hexutil::decode(hex.trim())
        .expect("hex")
        .try_into()
        .expect("80");
    BlockHeader {
        merkle_root: header::merkle_root(&raw),
        block_hash: header::block_hash(&raw),
    }
}

pub fn digest_at(size: u64, root: Hash, issued_at: &str) -> (DigestId, Digest) {
    (
        id(size),
        Digest {
            tip_seq: RevisionSeq(size - 1),
            tree_size: size,
            root,
            issued_at: issued_at.to_string(),
        },
    )
}

pub fn anchor(size: u64, root: Hash, state: AnchorState) -> Anchor {
    Anchor {
        digest_id: id(size),
        ledger: LedgerId::new("l".to_string()),
        root,
        state,
        version: 0,
        attempts: 0,
        requested_at: 0,
        submitted_at: None,
        last_error: None,
    }
}

pub fn confirmed(height: u64, proof: Vec<u8>) -> AnchorState {
    AnchorState::Confirmed {
        bitcoin_height: height,
        bitcoin_block_hash: [0; 32],
        proof_bytes: proof,
    }
}

/// One digest of size 1 with the given anchor and header outcome at `HEIGHT`.
pub fn one_digest(
    root: Hash,
    anchor: Option<Anchor>,
    outcome: Option<HeaderOutcome>,
) -> VerificationInputs {
    let mut i = inputs(
        vec![],
        vec![digest_at(1, root, "2026-01-01T00:00:00Z")],
        vec![],
    );
    i.anchors.insert(id(1), anchor);
    if let Some(o) = outcome {
        i.headers.insert(HEIGHT, o);
    }
    i
}

/// The real proof, its own stamped root and the real header: a passing set.
pub fn real_inputs() -> VerificationInputs {
    let root = proof_root();
    let a = anchor(1, root, confirmed(HEIGHT, proof_bytes()));
    one_digest(root, Some(a), Some(HeaderOutcome::Found(real_header())))
}
