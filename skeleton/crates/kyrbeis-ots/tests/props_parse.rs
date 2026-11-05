//! Property tests for `parse` and `serialize` (ANC-8.5, ANC-8.6).
use kyrbeis_ots::parse::parse;
use kyrbeis_ots::proof::{Attestation, Node, Op, Proof};
use kyrbeis_ots::serialize::serialize;
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_parse.txt",
        ))),
        ..ProptestConfig::default()
    }
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        Just(Op::Sha256),
        Just(Op::Ripemd160),
        prop::collection::vec(any::<u8>(), 0..64).prop_map(Op::Append),
        prop::collection::vec(any::<u8>(), 0..64).prop_map(Op::Prepend),
    ]
}

fn attestation() -> impl Strategy<Value = Attestation> {
    prop_oneof![
        any::<u64>().prop_map(|height| Attestation::Bitcoin { height }),
        "[a-z0-9:/._-]{0,40}".prop_map(|url| Attestation::Pending { url }),
    ]
}

/// A fork child must be a leaf or a step; wrap a fork so it stays representable.
fn as_child(n: Node) -> Node {
    match n {
        Node::Fork(_) => Node::Step {
            op: Op::Sha256,
            next: Box::new(n),
        },
        other => other,
    }
}

/// Only trees the format can express: forks have 2 or more children and no
/// fork is a direct child of a fork. Small enough to stay inside the limits.
fn node() -> impl Strategy<Value = Node> {
    let leaf = attestation().prop_map(Node::Attest);
    leaf.prop_recursive(5, 32, 4, |inner| {
        prop_oneof![
            (op(), inner.clone()).prop_map(|(op, next)| Node::Step {
                op,
                next: Box::new(next)
            }),
            prop::collection::vec(inner.prop_map(as_child), 2..5).prop_map(Node::Fork),
        ]
    })
}

fn proof() -> impl Strategy<Value = Proof> {
    (any::<[u8; 32]>(), node()).prop_map(|(digest, tree)| Proof { digest, tree })
}

proptest! {
    #![proptest_config(config())]

    // Feature: anchoring, Property 2: Proof round trip
    // proves ANC-8.6
    #[test]
    fn parse_inverts_serialize(p in proof()) {
        let bytes = serialize(&p);
        prop_assert_eq!(parse(&bytes), Ok(p));
    }

    // Feature: anchoring, Property 2: Proof round trip
    // proves ANC-8.6
    #[test]
    fn serialize_inverts_parse_on_canonical_bytes(p in proof()) {
        let bytes = serialize(&p);
        let again = serialize(&parse(&bytes).unwrap());
        prop_assert_eq!(again, bytes);
    }

    // Feature: anchoring, Property 1: The parser never panics
    // proves ANC-8.5
    #[test]
    fn parse_never_panics_on_arbitrary_bytes(b in prop::collection::vec(any::<u8>(), 0..512)) {
        let _ = parse(&b);
    }

    // Feature: anchoring, Property 1: The parser never panics
    // proves ANC-8.5
    #[test]
    fn parse_never_panics_on_mutated_proofs(
        p in proof(),
        edits in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..6),
        cut in any::<prop::sample::Index>(),
    ) {
        let mut bytes = serialize(&p);
        for (i, v) in &edits {
            let at = i.index(bytes.len());
            bytes[at] = *v;
        }
        let _ = parse(&bytes);
        bytes.truncate(cut.index(bytes.len() + 1));
        let _ = parse(&bytes);
    }

    // proves ANC-8.5, ANC-8.6
    #[test]
    fn whatever_parses_reparses_to_the_same_proof(
        p in proof(),
        edits in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..4),
    ) {
        let mut bytes = serialize(&p);
        for (i, v) in &edits {
            let at = i.index(bytes.len());
            bytes[at] = *v;
        }
        if let Ok(q) = parse(&bytes) {
            prop_assert_eq!(parse(&serialize(&q)), Ok(q));
        }
    }
}
