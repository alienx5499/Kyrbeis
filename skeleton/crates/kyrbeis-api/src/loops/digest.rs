//! Digest pass (LOOP-1): one digest for each ledger that has revisions after
//! the tip of its newest digest.
use crate::backend::Backend;
use crate::catalog::Catalog;
use kyrbeis_ledger::domain::journal::DigestId;
use kyrbeis_ledger::{
    AppError, Clock, DigestStore, IdGenerator, IssueDigest, JournalStore, issue_digest,
};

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
        let next_seq = journal.load_tip(&ledger).await?.next_seq();
        let covered = digests
            .list(&ledger)
            .await?
            .iter()
            .map(|(_, d)| d.tip_seq.0 + 1)
            .max()
            .unwrap_or(0);
        if next_seq > covered {
            let id = issue_digest(journal, digests, clock, ids, IssueDigest { ledger }).await?;
            issued.push(id);
        }
    }
    Ok(issued)
}

/// One pass through a backend.
pub async fn pass(backend: &dyn Backend) -> Result<Vec<DigestId>, AppError> {
    backend.digest_pass().await
}
