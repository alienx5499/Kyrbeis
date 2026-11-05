//! Anchor states, block headers and the retry budget.
use kyrbeis_ledger::Hash;
use kyrbeis_ots::proof::Receipt;

/// Where an anchor is in its life. `Confirmed` and `Failed` are terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnchorState {
    /// Waiting for submission to a calendar.
    Requested,
    /// Submitted; holds the calendars' receipts.
    Pending { receipts: Vec<Receipt> },
    /// Verified against a Bitcoin block header.
    Confirmed {
        bitcoin_height: u64,
        bitcoin_block_hash: Hash,
        proof_bytes: Vec<u8>,
    },
    /// Gave up after the whole retry budget.
    Failed { reason: String },
}

/// What a Bitcoin header source tells us about one block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockHeader {
    /// Merkle root in the raw 80-byte header byte order, as OTS attests it.
    pub merkle_root: Hash,
    pub block_hash: Hash,
}

/// How long and how often an anchor may fail before it is marked `Failed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryBudget {
    pub max_attempts: u32,
    pub max_age_secs: u64,
}
