// Query handlers: read-only. They call only `revisions` and `get`, never a write.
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
    let all = store.revisions(ledger, 0..u64::MAX).await?;
    Ok(all
        .into_iter()
        .filter(|r| &r.table == table && &r.document_id == document)
        .collect())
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
