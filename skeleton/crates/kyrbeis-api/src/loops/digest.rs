//! Digest pass (LOOP-1): one digest for each ledger that has revisions after
//! the tip of its newest digest.
use crate::backend::Backend;
use crate::catalog::Catalog;
use kyrbeis_ledger::domain::journal::DigestId;
use kyrbeis_ledger::{AppError, Clock, DigestStore, IdGenerator, JournalStore, digest_if_behind};

/// The pass over ports; `impl_backend!` instantiates it on concrete types.
pub async fn run<J, D, K, I, C>(
    journal: &J,
    digests: &D,
    clock: &K,
    ids: &I,
    catalog: &C,
) -> Result<Vec<DigestId>, AppError>
where
    J: JournalStore,
    D: DigestStore,
    K: Clock,
    I: IdGenerator,
    C: Catalog,
{
    let mut issued = Vec::new();
    for ledger in catalog.ledger_ids().await? {
        if let Some(id) = digest_if_behind(journal, digests, clock, ids, &ledger).await? {
            issued.push(id);
        }
    }
    Ok(issued)
}

/// One pass through a backend.
pub async fn pass(backend: &dyn Backend) -> Result<Vec<DigestId>, AppError> {
    backend.digest_pass().await
}
