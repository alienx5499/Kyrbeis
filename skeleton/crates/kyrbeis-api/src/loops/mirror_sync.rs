//! Mirror sync (LOOP-2.2, LOOP-2.3). Publishing is idempotent in the Mirror
//! (LOOP-2.4), so a repeat or a restart writes nothing new.
use crate::catalog::Catalog;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_ledger::{AppError, DigestStore};
use std::collections::HashMap;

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
    let mirrored = mirror.entries(ledger).await?;
    let mut entries = HashMap::with_capacity(mirrored.len());
    for e in &mirrored {
        // The first entry of an id wins, as a front-to-back search would.
        entries.entry(e.digest_id.as_str()).or_insert(e);
    }
    let list = digests.list(ledger).await?;
    // One anchor read for every digest that still lacks its proof in the mirror.
    let wanted: Vec<_> = list
        .iter()
        .filter(|(id, _)| !entries.get(id.as_str()).is_some_and(|e| e.ots.is_some()))
        .map(|(id, _)| id.clone())
        .collect();
    let found: HashMap<String, _> = anchors
        .get_many(&wanted)
        .await?
        .into_iter()
        .filter(|a| &a.ledger == ledger)
        .map(|a| (a.digest_id.as_str().to_owned(), a.state))
        .collect();
    for (id, d) in list {
        let known = entries.get(id.as_str()).copied();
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
        if let Some(AnchorState::Confirmed { proof_bytes, .. }) = found.get(id.as_str()) {
            mirror
                .publish(&MirrorEntry {
                    ots: Some(proof_bytes.clone()),
                    ..base
                })
                .await?;
            *published += 1;
        }
    }
    Ok(())
}
