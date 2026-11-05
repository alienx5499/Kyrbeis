//! Writer for the detached OTS format; the exact inverse of `parse`.
//!
//! A fork writes `0xff` before every child except the last. The format can
//! only express forks with two or more children whose children are not
//! themselves forks; `parse` never produces anything else, and `serialize`
//! assumes the same shape.
use crate::proof::{
    Attestation, BITCOIN_TAG, MAGIC, Node, Op, PENDING_TAG, Proof, TAG_APPEND, TAG_ATTESTATION,
    TAG_FORK, TAG_PREPEND, TAG_RIPEMD160, TAG_SHA256, VERSION,
};
use crate::varint::write_varuint;

/// Write `proof` as a detached `.ots` file.
pub fn serialize(proof: &Proof) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    write_varuint(&mut out, VERSION);
    out.push(TAG_SHA256);
    out.extend_from_slice(&proof.digest);
    timestamp(&mut out, &proof.tree);
    out
}

fn timestamp(out: &mut Vec<u8>, node: &Node) {
    match node {
        Node::Fork(kids) => {
            let last = kids.len().saturating_sub(1);
            for (i, kid) in kids.iter().enumerate() {
                if i < last {
                    out.push(TAG_FORK);
                }
                item(out, kid);
            }
        }
        other => item(out, other),
    }
}

fn item(out: &mut Vec<u8>, node: &Node) {
    match node {
        Node::Attest(a) => attestation(out, a),
        Node::Step { op, next } => {
            match op {
                Op::Sha256 => out.push(TAG_SHA256),
                Op::Ripemd160 => out.push(TAG_RIPEMD160),
                Op::Append(arg) => var_bytes(out, TAG_APPEND, arg),
                Op::Prepend(arg) => var_bytes(out, TAG_PREPEND, arg),
            }
            timestamp(out, next);
        }
        // Not expressible as a fork child; written as its own timestamp.
        Node::Fork(_) => timestamp(out, node),
    }
}

fn var_bytes(out: &mut Vec<u8>, tag: u8, arg: &[u8]) {
    out.push(tag);
    write_varuint(out, arg.len() as u64);
    out.extend_from_slice(arg);
}

fn attestation(out: &mut Vec<u8>, a: &Attestation) {
    out.push(TAG_ATTESTATION);
    let mut payload = Vec::new();
    match a {
        Attestation::Bitcoin { height } => {
            out.extend_from_slice(&BITCOIN_TAG);
            write_varuint(&mut payload, *height);
        }
        Attestation::Pending { url } => {
            out.extend_from_slice(&PENDING_TAG);
            write_varuint(&mut payload, url.len() as u64);
            payload.extend_from_slice(url.as_bytes());
        }
    }
    write_varuint(out, payload.len() as u64);
    out.extend_from_slice(&payload);
}
