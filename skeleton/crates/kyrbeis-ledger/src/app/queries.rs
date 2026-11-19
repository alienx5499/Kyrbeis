// Query handlers: read-only. They call only read methods, never a write.
use super::error::AppError;
use super::ports::{DigestStore, JournalStore};
use crate::domain::journal::{Digest, DigestId, DocumentId, LedgerId, RevisionRecord, TableName};

/// Every revision of one document, in version order (journal order).
pub async fn get_history<S: JournalStore>(
    store: &S,
    ledger: &LedgerId,
    table: &TableName,
    document: &DocumentId,
) -> Result<Vec<RevisionRecord>, AppError> {
    store.document_revisions(ledger, table, document).await
}

/// The current revision, or `None` when the document is unknown or deleted.
pub async fn get_document<S: JournalStore>(
    store: &S,
    ledger: &LedgerId,
    table: &TableName,
    document: &DocumentId,
) -> Result<Option<RevisionRecord>, AppError> {
    let history = get_history(store, ledger, table, document).await?;
    Ok(history.into_iter().last().filter(|r| !r.deleted))
}

/// A stored digest, or `UnknownDigest`.
pub async fn get_digest<D: DigestStore>(
    digests: &D,
    ledger: &LedgerId,
    id: &DigestId,
) -> Result<Digest, AppError> {
    digests
        .get(ledger, id)
        .await?
        .ok_or(AppError::UnknownDigest)
}

/// `UnknownLedger` when the ledger does not exist. An empty range reads no rows.
async fn ensure_ledger<S: JournalStore>(store: &S, ledger: &LedgerId) -> Result<(), AppError> {
    store.revisions(ledger, 0..0).await.map(|_| ())
}

/// Digests of a ledger. An unknown ledger is an error, not an empty list.
pub async fn list_digests_checked<S: JournalStore, D: DigestStore>(
    store: &S,
    digests: &D,
    ledger: &LedgerId,
) -> Result<Vec<(DigestId, Digest)>, AppError> {
    ensure_ledger(store, ledger).await?;
    digests.list(ledger).await
}

/// The newest revision of the document with `seq <= tip_seq` of the digest.
/// `UnknownDigest` when the ledger has no such digest, `None` when the document
/// has no revision at that tip.
pub async fn get_head<S: JournalStore, D: DigestStore>(
    store: &S,
    digests: &D,
    ledger: &LedgerId,
    table: &TableName,
    document: &DocumentId,
    digest: &DigestId,
) -> Result<Option<RevisionRecord>, AppError> {
    ensure_ledger(store, ledger).await?;
    let tip = get_digest(digests, ledger, digest).await?.tip_seq.0;
    let history = get_history(store, ledger, table, document).await?;
    Ok(history.into_iter().rev().find(|r| r.seq.0 <= tip))
}
