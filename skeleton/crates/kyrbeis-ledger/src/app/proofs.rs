// Proof queries: read-only. Each call rebuilds the Merkle tree from stored leaf hashes; no cache.
use super::error::AppError;
use super::ports::{DigestStore, JournalStore};
use super::queries::get_digest;
use crate::domain::journal::{DigestId, LedgerId};
use crate::domain::merkle::{ConsistencyProof, Hash, InclusionProof, MerkleTree};

/// The first `size` stored leaf hashes, in seq order.
async fn stored_leaves<S: JournalStore>(
    store: &S,
    ledger: &LedgerId,
    size: u64,
) -> Result<Vec<Hash>, AppError> {
    let records = store.revisions(ledger, 0..size).await?;
    Ok(records.iter().map(|r| r.leaf_hash).collect())
}

/// An inclusion proof for revision `seq` in the digest's tree, with its leaf hash.
pub async fn prove_inclusion<S: JournalStore, D: DigestStore>(
    store: &S,
    digests: &D,
    ledger: &LedgerId,
    seq: u64,
    digest_id: &DigestId,
) -> Result<(InclusionProof, Hash), AppError> {
    let digest = get_digest(digests, ledger, digest_id).await?;
    if seq >= digest.tree_size {
        return Err(AppError::ProofOutOfRange);
    }
    let leaves = stored_leaves(store, ledger, digest.tree_size).await?;
    let index = usize::try_from(seq).map_err(|_| AppError::ProofOutOfRange)?;
    let leaf = *leaves.get(index).ok_or(AppError::ProofOutOfRange)?;
    let proof = MerkleTree::from_leaves(leaves)
        .inclusion_proof(seq, digest.tree_size)
        .map_err(|_| AppError::ProofOutOfRange)?;
    Ok((proof, leaf))
}

/// A consistency proof from the old digest's tree to the new digest's tree.
pub async fn prove_consistency<S: JournalStore, D: DigestStore>(
    store: &S,
    digests: &D,
    ledger: &LedgerId,
    old_digest_id: &DigestId,
    new_digest_id: &DigestId,
) -> Result<ConsistencyProof, AppError> {
    let old = get_digest(digests, ledger, old_digest_id).await?;
    let new = get_digest(digests, ledger, new_digest_id).await?;
    if old.tree_size > new.tree_size {
        return Err(AppError::ProofOutOfRange);
    }
    let leaves = stored_leaves(store, ledger, new.tree_size).await?;
    MerkleTree::from_leaves(leaves)
        .consistency_proof(old.tree_size, new.tree_size)
        .map_err(|_| AppError::ProofOutOfRange)
}
