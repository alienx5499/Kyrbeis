//! Follow a proof's operations from the root to every attestation (ANC-9).
use ripemd::Ripemd160;
use sha2::{Digest, Sha256};

use crate::error::OtsError;
use crate::proof::{Node, Op, Proof, Reached};

/// Return every attestation reached from `root`, each with its computed message.
///
/// Fails with `RootMismatch` when the proof stamps a different digest.
/// Attestations come in tree order. Nothing here says a Bitcoin attestation
/// is true; the caller must compare the message with a block header.
pub fn verify(p: &Proof, root: &[u8; 32]) -> Result<Vec<Reached>, OtsError> {
    if &p.digest != root {
        return Err(OtsError::RootMismatch);
    }
    let mut out = Vec::new();
    // Explicit stack: depth is bounded by the parser, but recursion is not needed.
    let mut stack: Vec<(&Node, Vec<u8>)> = vec![(&p.tree, root.to_vec())];
    while let Some((node, msg)) = stack.pop() {
        match node {
            Node::Attest(a) => out.push(Reached {
                attestation: a.clone(),
                message: msg,
            }),
            Node::Step { op, next } => stack.push((next, apply(op, &msg))),
            Node::Fork(kids) => {
                for kid in kids.iter().rev() {
                    stack.push((kid, msg.clone()));
                }
            }
        }
    }
    Ok(out)
}

fn apply(op: &Op, msg: &[u8]) -> Vec<u8> {
    match op {
        Op::Sha256 => Sha256::digest(msg).to_vec(),
        Op::Ripemd160 => Ripemd160::digest(msg).to_vec(),
        Op::Append(x) => [msg, x.as_slice()].concat(),
        Op::Prepend(x) => [x.as_slice(), msg].concat(),
    }
}
