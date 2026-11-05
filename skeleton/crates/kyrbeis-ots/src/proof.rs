//! Proof types and wire constants for the detached OTS format.

/// Magic bytes that start every detached proof.
pub const MAGIC: &[u8] = b"\x00OpenTimestamps\x00\x00Proof\x00\xbf\x89\xe2\xe8\x84\xe8\x92\x94";
/// The only supported format version.
pub const VERSION: u64 = 1;
/// Tag for the sha256 operation and for the sha256 file digest type.
pub const TAG_SHA256: u8 = 0x08;
/// Tag for the ripemd160 operation.
pub const TAG_RIPEMD160: u8 = 0x03;
/// Tag for the append operation.
pub const TAG_APPEND: u8 = 0xf0;
/// Tag for the prepend operation.
pub const TAG_PREPEND: u8 = 0xf1;
/// Tag that starts an attestation.
pub const TAG_ATTESTATION: u8 = 0x00;
/// Tag that introduces every fork child except the last.
pub const TAG_FORK: u8 = 0xff;
/// Attestation tag of a Bitcoin block header.
pub const BITCOIN_TAG: [u8; 8] = [0x05, 0x88, 0x96, 0x0d, 0x73, 0xd7, 0x19, 0x01];
/// Attestation tag of a pending calendar commitment.
pub const PENDING_TAG: [u8; 8] = [0x83, 0xdf, 0xe3, 0x0d, 0x2e, 0xf9, 0x0c, 0x8e];

/// A detached proof: the stamped sha256 digest and the operation tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof {
    /// The file digest the proof starts from.
    pub digest: [u8; 32],
    /// What happens to the digest, ending in attestations.
    pub tree: Node,
}

/// One node of the operation tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// A leaf claim about the current message.
    Attest(Attestation),
    /// Apply `op` to the message, then continue with `next`.
    Step {
        /// The operation applied.
        op: Op,
        /// The rest of the path.
        next: Box<Node>,
    },
    /// Several paths from the same message.
    Fork(Vec<Node>),
}

/// An operation on the running message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    /// Replace the message by its sha256.
    Sha256,
    /// Replace the message by its ripemd160 (older Bitcoin-confirmed proofs use it).
    Ripemd160,
    /// Append bytes to the message.
    Append(Vec<u8>),
    /// Prepend bytes to the message.
    Prepend(Vec<u8>),
}

/// A claim that the message was committed somewhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attestation {
    /// A calendar promised to anchor it; no Bitcoin block yet.
    Pending {
        /// Calendar URL.
        url: String,
    },
    /// The message is the merkle root of the Bitcoin block at `height`.
    Bitcoin {
        /// Bitcoin block height.
        height: u64,
    },
}

/// A calendar's raw answer to a submission, kept verbatim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    /// Calendar URL that issued it.
    pub calendar: String,
    /// The calendar's timestamp fragment.
    pub bytes: Vec<u8>,
}

/// An attestation reached during verification, with its computed message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reached {
    /// The attestation at the leaf.
    pub attestation: Attestation,
    /// The message the operations produced at that leaf.
    pub message: Vec<u8>,
}
