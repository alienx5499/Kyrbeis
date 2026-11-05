// Maps a write to the `PreimageInput` that `kyrbeis-hash` canonicalizes (JRN-9.1).
use super::ids::LedgerId;
use super::write::{DocumentWrite, WriteOp};
use kyrbeis_hash::{Meta, Op, PreimageInput};

const PREIMAGE_VERSION: u32 = 1;

/// Builds the preimage input of one revision. `deleted` stays outside it.
pub(super) fn build_input(
    ledger: &LedgerId,
    seq: u64,
    block_height: u64,
    version: u64,
    write: &DocumentWrite,
) -> PreimageInput {
    let (op, data) = match &write.op {
        WriteOp::Put { data } => (Op::Put, Some(data.clone())),
        WriteOp::Delete => (Op::Delete, None),
    };
    PreimageInput {
        v: PREIMAGE_VERSION,
        ledger: ledger.as_str().to_string(),
        seq,
        block_height,
        table: write.table.as_str().to_string(),
        document_id: write.document_id.as_str().to_string(),
        version,
        op,
        meta: Meta {
            actor: write.meta.actor.clone(),
            reason: write.meta.reason.clone(),
            at: write.meta.at.clone(),
        },
        data,
    }
}
