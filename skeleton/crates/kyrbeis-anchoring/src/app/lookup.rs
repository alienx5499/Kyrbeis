//! Anchor lookup: the anchor of a digest belongs to the asked ledger.
use super::error::AnchoringError;
use super::ports::AnchorStore;
use crate::domain::anchor::Anchor;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};

/// One keyed lookup. An anchor of another ledger is `None`.
pub async fn anchor_for_ledger<A: AnchorStore>(
    anchors: &A,
    ledger: &LedgerId,
    digest: &DigestId,
) -> Result<Option<Anchor>, AnchoringError> {
    Ok(anchors.get(digest).await?.filter(|a| &a.ledger == ledger))
}
