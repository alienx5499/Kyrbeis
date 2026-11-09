//! Mirror sync (LOOP-2.2, LOOP-2.3). Publishing is idempotent in the Mirror
//! (LOOP-2.4), so a repeat or a restart writes nothing new.
use crate::catalog::Catalog;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::{AppError, DigestStore};

/// Publishes every digest the mirror lacks without a proof, then publishes the
/// entry again with the `.ots` bytes once its anchor is confirmed. Returns the
/// number of `publish` calls made.
pub async fn sync<D, A, M, C>(
    digests: &D,
    anchors: &A,
    mirror: &M,
    catalog: &C,
) -> Result<usize, AppError>
where
    D: DigestStore,
    A: AnchorStore,
    M: Mirror,
    C: Catalog,
{
    let mut published = 0;
    for ledger in catalog.ledger_ids().await? {
        let entries = mirror.entries(&ledger).await?;
        for (id, d) in digests.list(&ledger).await? {
            let known = entries.iter().find(|e| e.digest_id == id);
            let base = MirrorEntry {
                ledger: ledger.clone(),
                digest_id: id.clone(),
                tree_size: d.tree_size,
                root: d.root,
                issued_at: d.issued_at.clone(),
                ots: None,
            };
            if known.is_none() {
                mirror.publish(&base).await?;
                published += 1;
            }
            if known.is_some_and(|e| e.ots.is_some()) {
                continue;
            }
            let anchor = anchors.get(&id).await?.filter(|a| a.ledger == ledger);
            if let Some(AnchorState::Confirmed { proof_bytes, .. }) = anchor.map(|a| a.state) {
                mirror
                    .publish(&MirrorEntry {
                        ots: Some(proof_bytes),
                        ..base
                    })
                    .await?;
                published += 1;
            }
        }
    }
    Ok(published)
}
