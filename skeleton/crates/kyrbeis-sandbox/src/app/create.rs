// Command: create a sandbox ledger, fill it with the demo data, then tamper.
use super::ports::{SandboxClock, SandboxRegistry, Tamperer};
use crate::domain::demo::{TABLE, blocks};
use crate::domain::error::SandboxError;
use crate::domain::notice::ID_PREFIX;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use kyrbeis_ledger::{
    AppError, CommitBlock, CreateLedger, CreateTable, DigestStore, IdGenerator, IssueDigest,
    JournalStore, commit_block, create_ledger, create_table, issue_digest,
};

/// Fixes the ledger id (prefixed, so it can be recorded before it exists) and
/// leaves digest ids to the wrapped generator.
struct SandboxIds<'a, I: IdGenerator> {
    ids: &'a I,
    ledger: LedgerId,
}

impl<I: IdGenerator> IdGenerator for SandboxIds<'_, I> {
    fn ledger_id(&self) -> LedgerId {
        self.ledger.clone()
    }
    fn digest_id(&self) -> DigestId {
        self.ids.digest_id()
    }
}

fn store(_: AppError) -> SandboxError {
    SandboxError::Store
}

/// Creates the sandbox ledger and returns its id. The registry row is written
/// first, so a crash leaves something the purge removes. On any error the
/// ledger is deleted; a failed delete is left for the purge.
pub async fn create_sandbox<J, D, I, K, R, T>(
    journal: &J,
    digests: &D,
    ids: &I,
    clock: &K,
    registry: &R,
    tamper: &T,
) -> Result<kyrbeis_ledger::domain::journal::LedgerId, SandboxError>
where
    J: JournalStore,
    D: DigestStore,
    I: IdGenerator,
    K: SandboxClock,
    R: SandboxRegistry,
    T: Tamperer,
{
    let ledger = LedgerId::new(format!("{ID_PREFIX}{}", ids.ledger_id().as_str()));
    let gen_ids = SandboxIds {
        ids,
        ledger: ledger.clone(),
    };
    registry.record(&ledger, clock.now_secs()).await?;
    match fill_and_tamper(journal, digests, &gen_ids, clock, tamper, &ledger).await {
        Ok(()) => Ok(ledger),
        Err(e) => {
            let _ = registry.delete(&ledger).await;
            Err(e)
        }
    }
}

async fn fill_and_tamper<J, D, I, K, T>(
    journal: &J,
    digests: &D,
    ids: &SandboxIds<'_, I>,
    clock: &K,
    tamper: &T,
    ledger: &LedgerId,
) -> Result<(), SandboxError>
where
    J: JournalStore,
    D: DigestStore,
    I: IdGenerator,
    K: SandboxClock,
    T: Tamperer,
{
    let name = String::new();
    create_ledger(journal, ids, CreateLedger { name })
        .await
        .map_err(store)?;
    let table = CreateTable {
        ledger: ledger.clone(),
        name: TABLE.to_string(),
    };
    create_table(journal, table).await.map_err(store)?;
    for writes in blocks(&clock.now()) {
        let command = CommitBlock {
            ledger: ledger.clone(),
            writes,
        };
        commit_block(journal, command).await.map_err(store)?;
    }
    let command = IssueDigest {
        ledger: ledger.clone(),
    };
    issue_digest(journal, digests, clock, ids, command)
        .await
        .map_err(store)?;
    match tamper.alter_demo_revision(ledger).await? {
        1 => Ok(()),
        _ => Err(SandboxError::TamperMismatch),
    }
}
