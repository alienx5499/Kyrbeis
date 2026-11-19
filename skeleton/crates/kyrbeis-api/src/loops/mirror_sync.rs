//! Mirror sync (LOOP-2.2, LOOP-2.3). Publishing is idempotent in the Mirror
//! (LOOP-2.4), so a repeat or a restart writes nothing new.
use crate::catalog::Catalog;
use kyrbeis_anchoring::app::lookup::anchor_for_ledger;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_ledger::{AppError, DigestStore};

/// Publishes every digest the mirror lacks without a proof, then publishes the
/// entry again with the `.ots` bytes once its anchor is confirmed. Returns the
/// number of `publish` calls made. A failing ledger does not stop the others:
/// every ledger is tried, then the first failure is returned.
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
    let mut first_err = None;
    for ledger in catalog.ledger_ids().await? {
        if let Err(e) = sync_ledger(digests, anchors, mirror, &ledger, &mut published).await {
            first_err.get_or_insert(e);
        }
    }
    first_err.map_or(Ok(published), Err)
}

/// One ledger's part of `sync`; adds each `publish` call to `published`.
async fn sync_ledger<D, A, M>(
    digests: &D,
    anchors: &A,
    mirror: &M,
    ledger: &LedgerId,
    published: &mut usize,
) -> Result<(), AppError>
where
    D: DigestStore,
    A: AnchorStore,
    M: Mirror,
{
    let entries = mirror.entries(ledger).await?;
    for (id, d) in digests.list(ledger).await? {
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
            *published += 1;
        }
        if known.is_some_and(|e| e.ots.is_some()) {
            continue;
        }
        let anchor = anchor_for_ledger(anchors, ledger, &id).await?;
        if let Some(AnchorState::Confirmed { proof_bytes, .. }) = anchor.map(|a| a.state) {
            mirror
                .publish(&MirrorEntry {
                    ots: Some(proof_bytes),
                    ..base
                })
                .await?;
            *published += 1;
        }
    }
    Ok(())
}
