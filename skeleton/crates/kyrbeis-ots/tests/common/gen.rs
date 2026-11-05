//! Proptest generators for proofs, shared by verify tests.
#![allow(dead_code)]

use kyrbeis_ots::proof::{Attestation, Node, Op, Proof};
use proptest::prelude::*;

pub fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        Just(Op::Sha256),
        Just(Op::Ripemd160),
        prop::collection::vec(any::<u8>(), 0..32).prop_map(Op::Append),
        prop::collection::vec(any::<u8>(), 0..32).prop_map(Op::Prepend),
    ]
}

pub fn attestation() -> impl Strategy<Value = Attestation> {
    prop_oneof![
        any::<u64>().prop_map(|height| Attestation::Bitcoin { height }),
        "[a-z0-9:/._-]{0,20}".prop_map(|url| Attestation::Pending { url }),
    ]
}

/// A fork child is never directly a fork.
fn as_child(n: Node) -> Node {
    match n {
        Node::Fork(_) => Node::Step {
            op: Op::Sha256,
            next: Box::new(n),
        },
        other => other,
    }
}

pub fn node() -> impl Strategy<Value = Node> {
    let leaf = attestation().prop_map(Node::Attest);
    leaf.prop_recursive(5, 40, 4, |inner| {
        prop_oneof![
            (op(), inner.clone()).prop_map(|(op, n)| Node::Step {
                op,
                next: Box::new(n)
            }),
            prop::collection::vec(inner.prop_map(as_child), 2..4).prop_map(Node::Fork),
        ]
    })
}

pub fn proof() -> impl Strategy<Value = Proof> {
    (any::<[u8; 32]>(), node()).prop_map(|(digest, tree)| Proof { digest, tree })
}
