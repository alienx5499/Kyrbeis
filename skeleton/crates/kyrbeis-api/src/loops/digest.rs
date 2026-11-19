//! Digest pass (LOOP-1): one digest for each ledger that has revisions after
//! the tip of its newest digest.
use crate::backend::Backend;
use crate::catalog::Catalog;
use kyrbeis_ledger::domain::journal::DigestId;
use kyrbeis_ledger::{AppError, Clock, DigestStore, IdGenerator, JournalStore, digest_if_behind};

/// The pass over ports; `impl_backend!` instantiates it on concrete types.
/// A failing ledger does not stop the pass: every ledger is tried, then the
/// first failure is returned (the runner logs its code), or the ids issued.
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
    let mut first_err = None;
    for ledger in catalog.ledger_ids().await? {
        match digest_if_behind(journal, digests, clock, ids, &ledger).await {
            Ok(Some(id)) => issued.push(id),
            Ok(None) => {}
            Err(e) => {
                first_err.get_or_insert(e);
            }
        }
    }
    first_err.map_or(Ok(issued), Err)
}

/// One pass through a backend.
pub async fn pass(backend: &dyn Backend) -> Result<Vec<DigestId>, AppError> {
    backend.digest_pass().await
}
