// Query: verify one sandbox ledger from its own journal and digests only.
use super::absent::Absent;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_ledger::{Clock, DigestStore, JournalStore};
use kyrbeis_verification::app::{ReadDigests, ReadJournal, VerifyError, verify_ledger};
use kyrbeis_verification::domain::{Report, VerifyConfig};

/// An absent ledger gives `UnknownLedger`. No anchor, mirror or header is read,
/// and the window is unbounded so a missing anchor is not a finding.
pub async fn verify_sandbox<J: JournalStore, D: DigestStore, K: Clock>(
    journal: &J,
    digests: &D,
    clock: &K,
    id: &LedgerId,
) -> Result<Report, VerifyError> {
    journal.load_tip(id).await?;
    let cfg = VerifyConfig {
        window_secs: u64::MAX,
    };
    verify_ledger(
        &ReadJournal(journal),
        &ReadDigests(digests),
        &Absent,
        &Absent,
        &Absent,
        clock,
        id,
        &cfg,
    )
    .await
}
