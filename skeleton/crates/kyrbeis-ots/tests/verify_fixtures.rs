//! Verify the supplied real-world fixtures and a hand-computed example (ANC-9).
//! Fixture tests skip with a message only when a fixture file is absent.
// proves ANC-9.1, ANC-9.2
mod common;
use common::*;
use kyrbeis_ots::error::OtsError;
use kyrbeis_ots::parse::parse;
use kyrbeis_ots::proof::{Attestation, Node, Op, Proof};
use kyrbeis_ots::verify::verify;

fn check_fixture(name: &str, file: &str) -> Vec<kyrbeis_ots::proof::Reached> {
    let Some(bytes) = fixture_or_skip(name, file) else {
        return Vec::new();
    };
    let proof = parse(&bytes).expect("fixture parses");
    let reached = verify(&proof, &proof.digest).expect("verifies against its own digest");
    assert!(
        !reached.is_empty(),
        "a proof reaches at least one attestation"
    );
    let mut wrong = proof.digest;
    wrong[0] ^= 0xff;
    assert_eq!(verify(&proof, &wrong), Err(OtsError::RootMismatch));
    reached
}

#[test]
fn pending_fixture_reaches_a_pending_attestation() {
    let reached = check_fixture(
        "pending_fixture_reaches_a_pending_attestation",
        PENDING_FILE,
    );
    if !reached.is_empty() {
        assert!(
            reached
                .iter()
                .any(|r| matches!(r.attestation, Attestation::Pending { .. }))
        );
    }
}

#[test]
fn confirmed_fixture_reaches_expected_merkle_root() {
    let name = "confirmed_fixture_reaches_expected_merkle_root";
    let reached = check_fixture(name, CONFIRMED_FILE);
    if reached.is_empty() {
        return;
    }
    let bitcoin: Vec<_> = reached
        .iter()
        .filter(|r| matches!(r.attestation, Attestation::Bitcoin { .. }))
        .collect();
    assert!(
        !bitcoin.is_empty(),
        "confirmed fixture reaches a Bitcoin attestation"
    );
    let Some(hex) = CONFIRMED_MERKLE_ROOT_HEX else {
        skip(name, "CONFIRMED_MERKLE_ROOT_HEX");
        return;
    };
    let expected = hex_decode(hex).expect("merkle root constant is hex");
    // The constant is in raw 80-byte header order, the order OTS attests and the
    // anchoring domain compares; an explorer's display order must not match.
    assert!(
        bitcoin.iter().any(|r| r.message == expected),
        "no Bitcoin attestation carries the expected merkle root"
    );
}

#[test]
fn hand_computed_sha256_append_prepend_and_fork() {
    // sha256 of 32 zero bytes, known value.
    let h = hex_decode("66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925").unwrap();
    let leaf = |height| Node::Attest(Attestation::Bitcoin { height });
    let step = |op, next| Node::Step {
        op,
        next: Box::new(next),
    };
    let tree = Node::Fork(vec![
        step(Op::Sha256, leaf(1)),
        step(
            Op::Append(vec![0xab]),
            step(Op::Prepend(vec![0xcd, 0xef]), leaf(2)),
        ),
    ]);
    let proof = Proof {
        digest: [0u8; 32],
        tree,
    };
    let reached = verify(&proof, &[0u8; 32]).unwrap();
    assert_eq!(reached.len(), 2);
    assert_eq!(reached[0].attestation, Attestation::Bitcoin { height: 1 });
    assert_eq!(reached[0].message, h);
    let mut second = vec![0xcd, 0xef];
    second.extend_from_slice(&[0u8; 32]);
    second.push(0xab);
    assert_eq!(reached[1].attestation, Attestation::Bitcoin { height: 2 });
    assert_eq!(reached[1].message, second);
}

#[test]
fn mismatched_root_is_an_error() {
    let proof = Proof {
        digest: [0u8; 32],
        tree: Node::Attest(Attestation::Bitcoin { height: 1 }),
    };
    assert_eq!(verify(&proof, &[1u8; 32]), Err(OtsError::RootMismatch));
}
