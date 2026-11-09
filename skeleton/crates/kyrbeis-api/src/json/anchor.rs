//! Anchors. Free-text error fields (`last_error`, the failure reason) are not
//! exposed: they can carry URLs from the calendars (API-3.6).
use super::hex;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AnchorJson {
    pub digest_id: String,
    pub ledger: String,
    pub root: String,
    pub state: &'static str,
    pub version: u64,
    pub attempts: u32,
    pub requested_at: u64,
    pub submitted_at: Option<u64>,
    /// Anchor height: the Bitcoin block height of confirmation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitcoin_height: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitcoin_block_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof_hex: Option<String>,
}

pub fn anchor_json(a: &Anchor) -> AnchorJson {
    let (state, height, block, proof) = match &a.state {
        AnchorState::Requested => ("requested", None, None, None),
        AnchorState::Pending { .. } => ("pending", None, None, None),
        AnchorState::Failed { .. } => ("failed", None, None, None),
        AnchorState::Confirmed {
            bitcoin_height,
            bitcoin_block_hash,
            proof_bytes,
        } => (
            "confirmed",
            Some(*bitcoin_height),
            Some(hex(bitcoin_block_hash)),
            Some(hex(proof_bytes)),
        ),
    };
    AnchorJson {
        digest_id: a.digest_id.as_str().to_string(),
        ledger: a.ledger.as_str().to_string(),
        root: hex(&a.root),
        state,
        version: a.version,
        attempts: a.attempts,
        requested_at: a.requested_at,
        submitted_at: a.submitted_at,
        bitcoin_height: height,
        bitcoin_block_hash: block,
        proof_hex: proof,
    }
}
