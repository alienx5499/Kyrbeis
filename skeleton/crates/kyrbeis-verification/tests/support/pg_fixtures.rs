//! Real OpenTimestamps proof and Bitcoin header, re-rooted for Postgres tests.
//! (`fixtures.rs` already holds the domain-test fixtures.)
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::{AnchorState, BlockHeader};
use kyrbeis_ledger::Hash;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use std::path::PathBuf;

pub const HEIGHT: u64 = 358391;

fn crates(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(rel)
}

/// Re-roots `confirmed.ots` at `root`; returns the proof bytes and the Bitcoin
/// message at `HEIGHT`.
pub fn anchor_for(root: Hash) -> (Vec<u8>, Hash) {
    let raw = std::fs::read(crates("kyrbeis-ots/tests/fixtures/confirmed.ots")).expect("ots");
    let mut proof = kyrbeis_ots::parse::parse(&raw).expect("parses");
    proof.digest = root;
    let bytes = kyrbeis_ots::serialize::serialize(&proof);
    let reached = kyrbeis_ots::verify::verify(&proof, &root).expect("verifies");
    let message = reached
        .iter()
        .find(|r| matches!(r.attestation, kyrbeis_ots::proof::Attestation::Bitcoin { height } if height == HEIGHT))
        .expect("bitcoin attestation");
    (
        bytes,
        message.message.as_slice().try_into().expect("32 bytes"),
    )
}

/// A confirmed anchor for `root` plus the header message it must meet.
pub fn confirmed_anchor(ledger: &LedgerId, id: &DigestId, root: Hash) -> (Anchor, Hash) {
    let (proof_bytes, message) = anchor_for(root);
    let state = AnchorState::Confirmed {
        bitcoin_height: HEIGHT,
        bitcoin_block_hash: [0; 32],
        proof_bytes,
    };
    let anchor = Anchor {
        digest_id: id.clone(),
        ledger: ledger.clone(),
        root,
        state,
        version: 0,
        attempts: 0,
        requested_at: 0,
        submitted_at: None,
        last_error: None,
    };
    (anchor, message)
}

/// Headers holding `message` as the merkle root of block `HEIGHT`.
pub fn headers_with(message: Hash) -> MemoryHeaders {
    let headers = MemoryHeaders::new();
    headers.set(
        HEIGHT,
        BlockHeader {
            merkle_root: message,
            block_hash: [0; 32],
        },
    );
    headers
}
