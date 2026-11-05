//! Parse and serialize the supplied real-world fixtures (ANC-15).
//! Skips with a message only when a fixture file is absent.
// proves ANC-8.1, ANC-8.2, ANC-8.6
mod common;
use common::*;
use kyrbeis_ots::parse::parse;
use kyrbeis_ots::proof::{Attestation, Node};
use kyrbeis_ots::serialize::serialize;

fn attestations(n: &Node, out: &mut Vec<Attestation>) {
    match n {
        Node::Attest(a) => out.push(a.clone()),
        Node::Step { next, .. } => attestations(next, out),
        Node::Fork(kids) => kids.iter().for_each(|k| attestations(k, out)),
    }
}

fn check_round_trip(bytes: &[u8]) -> Vec<Attestation> {
    let proof = parse(bytes).expect("fixture parses");
    assert_eq!(
        serialize(&proof),
        bytes,
        "serialize is the inverse of parse"
    );
    let mut found = Vec::new();
    attestations(&proof.tree, &mut found);
    assert!(
        !found.is_empty(),
        "a proof ends in at least one attestation"
    );
    found
}

#[test]
fn pending_fixture_parses_and_round_trips() {
    let Some(bytes) = fixture_or_skip("pending_fixture_parses_and_round_trips", PENDING_FILE)
    else {
        return;
    };
    let found = check_round_trip(&bytes);
    assert!(
        found
            .iter()
            .any(|a| matches!(a, Attestation::Pending { .. }))
    );
}

#[test]
fn confirmed_fixture_parses_and_round_trips() {
    let Some(bytes) = fixture_or_skip("confirmed_fixture_parses_and_round_trips", CONFIRMED_FILE)
    else {
        return;
    };
    let found = check_round_trip(&bytes);
    let heights: Vec<u64> = found
        .iter()
        .filter_map(|a| {
            if let Attestation::Bitcoin { height } = a {
                Some(*height)
            } else {
                None
            }
        })
        .collect();
    assert!(
        !heights.is_empty(),
        "confirmed fixture holds a Bitcoin attestation"
    );
    match CONFIRMED_BLOCK_HEIGHT {
        Some(h) => assert!(heights.contains(&h)),
        None => skip(
            "confirmed_fixture_parses_and_round_trips",
            "CONFIRMED_BLOCK_HEIGHT",
        ),
    }
}
