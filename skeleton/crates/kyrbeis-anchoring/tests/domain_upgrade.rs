//! `upgrade` examples (ANC-2.3, 4.1, 5.1, 5.2, 5.5).
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::error::AnchorError;
use kyrbeis_anchoring::domain::events::AnchorEvent;
use kyrbeis_anchoring::domain::request::{RequestInput, request};
use kyrbeis_anchoring::domain::state::{AnchorState, BlockHeader};
use kyrbeis_anchoring::domain::submission::{SubmissionResult, record_submission};
use kyrbeis_anchoring::domain::upgrade::{UpgradeResult, upgrade};
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ots::proof::{Attestation, Node, Op, Proof, Receipt};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const ROOT: [u8; 32] = [7u8; 32];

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

/// The message after `append(salt)` then sha256, folded by hand.
fn fold(root: &[u8; 32], salt: &[u8]) -> [u8; 32] {
    Sha256::digest([root.as_slice(), salt].concat()).into()
}

fn branch(salt: &[u8], height: u64) -> Node {
    Node::Step {
        op: Op::Append(salt.to_vec()),
        next: Box::new(Node::Step {
            op: Op::Sha256,
            next: Box::new(Node::Attest(Attestation::Bitcoin { height })),
        }),
    }
}

fn proof_bytes(root: [u8; 32], tree: Node) -> Vec<u8> {
    kyrbeis_ots::serialize::serialize(&Proof { digest: root, tree })
}

fn header(merkle_root: [u8; 32], tag: u8) -> BlockHeader {
    BlockHeader {
        merkle_root,
        block_hash: [tag; 32],
    }
}

fn result(bytes: Vec<u8>) -> UpgradeResult {
    UpgradeResult {
        root: ROOT,
        proof_bytes: bytes,
    }
}

#[test]
fn matching_header_confirms_with_height_hash_proof_and_event() {
    let a = pending(ROOT);
    let bytes = proof_bytes(ROOT, branch(b"salt", 800_000));
    let headers = BTreeMap::from([(800_000, header(fold(&ROOT, b"salt"), 9))]);
    let (b, ev) = upgrade(&a, result(bytes.clone()), &headers).unwrap();
    assert_eq!(
        b.state,
        AnchorState::Confirmed {
            bitcoin_height: 800_000,
            bitcoin_block_hash: [9u8; 32],
            proof_bytes: bytes
        }
    );
    assert_eq!(b.version, a.version + 1);
    assert_eq!(b.root, a.root);
    assert_eq!(
        ev,
        AnchorEvent::AnchorConfirmed {
            digest_id: a.digest_id.clone(),
            bitcoin_height: 800_000
        }
    );
}

#[test]
fn differing_header_is_refused_and_anchor_stays_pending() {
    let a = pending(ROOT);
    let before = a.clone();
    let bytes = proof_bytes(ROOT, branch(b"salt", 5));
    let headers = BTreeMap::from([(5, header([0u8; 32], 1))]);
    assert_eq!(
        upgrade(&a, result(bytes), &headers).unwrap_err(),
        AnchorError::HeaderRefused
    );
    assert_eq!(a, before);
}

#[test]
fn missing_header_is_refused() {
    let a = pending(ROOT);
    let bytes = proof_bytes(ROOT, branch(b"salt", 5));
    let headers = BTreeMap::from([(6, header(fold(&ROOT, b"salt"), 1))]);
    assert_eq!(
        upgrade(&a, result(bytes), &headers).unwrap_err(),
        AnchorError::HeaderRefused
    );
    assert_eq!(
        upgrade(
            &a,
            result(proof_bytes(ROOT, branch(b"s", 5))),
            &BTreeMap::new()
        )
        .unwrap_err(),
        AnchorError::HeaderRefused
    );
}

#[test]
fn lowest_matching_height_wins() {
    let a = pending(ROOT);
    let tree = Node::Fork(vec![
        branch(b"hi", 900),
        branch(b"lo", 700),
        branch(b"mid", 800),
    ]);
    let bytes = proof_bytes(ROOT, tree);
    let headers = BTreeMap::from([
        (900, header(fold(&ROOT, b"hi"), 3)),
        (800, header(fold(&ROOT, b"mid"), 2)),
        (700, header(fold(&ROOT, b"lo"), 1)),
    ]);
    let (b, _) = upgrade(&a, result(bytes.clone()), &headers).unwrap();
    assert!(
        matches!(b.state, AnchorState::Confirmed { bitcoin_height: 700, bitcoin_block_hash, .. } if bitcoin_block_hash == [1u8; 32])
    );

    // A non-matching lower height is skipped; the lowest *matching* one wins.
    let headers = BTreeMap::from([
        (900, header(fold(&ROOT, b"hi"), 3)),
        (800, header(fold(&ROOT, b"mid"), 2)),
        (700, header([0u8; 32], 1)),
    ]);
    let (b, _) = upgrade(&a, result(bytes), &headers).unwrap();
    assert!(matches!(
        b.state,
        AnchorState::Confirmed {
            bitcoin_height: 800,
            ..
        }
    ));
}

#[test]
fn pending_only_proof_is_refused() {
    let a = pending(ROOT);
    let tree = Node::Attest(Attestation::Pending {
        url: "https://cal.example".to_string(),
    });
    let err = upgrade(&a, result(proof_bytes(ROOT, tree)), &BTreeMap::new()).unwrap_err();
    assert_eq!(err, AnchorError::HeaderRefused);
}

#[test]
fn unparseable_or_wrong_digest_proof_is_bad_proof() {
    let a = pending(ROOT);
    let before = a.clone();
    assert_eq!(
        upgrade(&a, result(vec![1, 2, 3]), &BTreeMap::new()).unwrap_err(),
        AnchorError::BadProof
    );
    let other = proof_bytes([8u8; 32], branch(b"s", 1));
    assert_eq!(
        upgrade(&a, result(other), &BTreeMap::new()).unwrap_err(),
        AnchorError::BadProof
    );
    assert_eq!(a, before);
}

#[test]
fn result_root_mismatch_is_rejected() {
    let a = pending(ROOT);
    let bytes = proof_bytes(ROOT, branch(b"s", 1));
    let err = upgrade(
        &a,
        UpgradeResult {
            root: [9u8; 32],
            proof_bytes: bytes,
        },
        &BTreeMap::new(),
    )
    .unwrap_err();
    assert_eq!(err, AnchorError::RootMismatch);
}

#[test]
fn non_pending_states_are_invalid_and_confirmed_rejects_everything() {
    let bytes = proof_bytes(ROOT, branch(b"salt", 5));
    let headers = BTreeMap::from([(5, header(fold(&ROOT, b"salt"), 1))]);
    let requested = request(
        RequestInput {
            ledger: LedgerId::new("acme".to_string()),
            digest_id: DigestId::new("d".to_string()),
            root: ROOT,
        },
        1,
    )
    .0;
    assert_eq!(
        upgrade(&requested, result(bytes.clone()), &headers).unwrap_err(),
        AnchorError::InvalidState
    );

    let (confirmed, _) = upgrade(&pending(ROOT), result(bytes.clone()), &headers).unwrap();
    let before = confirmed.clone();
    assert_eq!(
        upgrade(&confirmed, result(bytes.clone()), &headers).unwrap_err(),
        AnchorError::InvalidState
    );
    assert_eq!(
        upgrade(&confirmed, result(vec![0]), &BTreeMap::new()).unwrap_err(),
        AnchorError::InvalidState
    );
    assert_eq!(confirmed, before);
}
