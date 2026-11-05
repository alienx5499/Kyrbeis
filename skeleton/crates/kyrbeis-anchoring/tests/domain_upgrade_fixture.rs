//! `upgrade` against the real confirmed fixture (ANC-5.1, 5.2).
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::error::AnchorError;
use kyrbeis_anchoring::domain::request::{RequestInput, request};
use kyrbeis_anchoring::domain::state::{AnchorState, BlockHeader};
use kyrbeis_anchoring::domain::submission::{SubmissionResult, record_submission};
use kyrbeis_anchoring::domain::upgrade::{UpgradeResult, upgrade};
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ots::proof::{Attestation, Receipt};
use std::collections::BTreeMap;

fn pending(root: [u8; 32]) -> Anchor {
    let a = request(
        RequestInput {
            ledger: LedgerId::new("acme".to_string()),
            digest_id: DigestId::new("d-1".to_string()),
            root,
        },
        1_000,
    )
    .0;
    let r = Receipt {
        calendar: "https://cal.example".to_string(),
        bytes: vec![1],
    };
    record_submission(
        &a,
        SubmissionResult {
            root,
            receipts: vec![r],
        },
        2_000,
    )
    .unwrap()
    .0
}

fn header(merkle_root: [u8; 32], tag: u8) -> BlockHeader {
    BlockHeader {
        merkle_root,
        block_hash: [tag; 32],
    }
}

#[test]
fn real_confirmed_fixture_flows_through_upgrade() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../kyrbeis-ots/tests/fixtures/confirmed.ots"
    );
    let Ok(bytes) = std::fs::read(path) else {
        eprintln!("skipped: confirmed.ots fixture not present");
        return;
    };
    let proof = kyrbeis_ots::parse::parse(&bytes).unwrap();
    let reached = kyrbeis_ots::verify::verify(&proof, &proof.digest).unwrap();
    let btc: Vec<_> = reached
        .iter()
        .filter_map(|r| match r.attestation {
            Attestation::Bitcoin { height } => Some((height, r.message.clone())),
            _ => None,
        })
        .collect();
    assert!(!btc.is_empty(), "fixture has no bitcoin attestation");
    let a = pending(proof.digest);
    let up = |h: &BTreeMap<u64, BlockHeader>| {
        upgrade(
            &a,
            UpgradeResult {
                root: proof.digest,
                proof_bytes: bytes.clone(),
            },
            h,
        )
    };
    // Wrong headers are refused.
    let wrong: BTreeMap<_, _> = btc
        .iter()
        .map(|(h, _)| (*h, header([0u8; 32], 1)))
        .collect();
    assert_eq!(up(&wrong).unwrap_err(), AnchorError::HeaderRefused);
    // Headers equal to the proof's own computed roots confirm (flow check only).
    let right: BTreeMap<_, _> = btc
        .iter()
        .map(|(h, m)| (*h, header(m.as_slice().try_into().unwrap(), 2)))
        .collect();
    let (b, _) = up(&right).unwrap();
    let lowest = btc.iter().map(|(h, _)| *h).min().unwrap();
    assert!(
        matches!(b.state, AnchorState::Confirmed { bitcoin_height, .. } if bitcoin_height == lowest)
    );
}
