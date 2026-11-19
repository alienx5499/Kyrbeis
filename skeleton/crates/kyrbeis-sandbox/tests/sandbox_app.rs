// Example tests for create_sandbox and verify_sandbox over the in-memory stores.
// proves S2.5, S3.1, S3.3, S5.1
use kyrbeis_ledger::domain::journal::{CommittedBlock, JournalEvent};
use kyrbeis_ledger::domain::journal::{LedgerId, RevisionRecord, TableName};
use kyrbeis_ledger::{AppError, JournalStore, MemoryDigestStore, MemoryIds, MemoryJournalStore};
use kyrbeis_sandbox::app::{
    MemorySandboxClock, MemorySandboxRegistry, SandboxRegistry, Tamperer, create_sandbox,
    verify_sandbox,
};
use kyrbeis_sandbox::domain::demo::{ORIGINAL_AMOUNT, TAMPERED_AMOUNT};
use kyrbeis_sandbox::domain::error::SandboxError;
use kyrbeis_sandbox::domain::notice::ID_PREFIX;
use kyrbeis_verification::app::VerifyError;
use kyrbeis_verification::domain::TamperFinding;
use std::ops::Range;

/// Reports a fixed number of rows changed; changes nothing.
struct Rows(u64);
impl Tamperer for Rows {
    async fn alter_demo_revision(&self, _l: &LedgerId) -> Result<u64, SandboxError> {
        Ok(self.0)
    }
}

/// A journal whose stored revision 1 has been altered, as the Tamper_Update does.
struct AlteredJournal(MemoryJournalStore);
impl JournalStore for AlteredJournal {
    async fn create_ledger(&self, id: &LedgerId) -> Result<(), AppError> {
        self.0.create_ledger(id).await
    }
    async fn load_tip(
        &self,
        id: &LedgerId,
    ) -> Result<kyrbeis_ledger::domain::journal::LedgerTip, AppError> {
        self.0.load_tip(id).await
    }
    async fn create_table(
        &self,
        id: &LedgerId,
        t: &TableName,
        e: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.0.create_table(id, t, e).await
    }
    async fn append_block(
        &self,
        id: &LedgerId,
        b: &CommittedBlock,
        e: &[JournalEvent],
    ) -> Result<(), AppError> {
        self.0.append_block(id, b, e).await
    }
    async fn revisions(
        &self,
        id: &LedgerId,
        r: Range<u64>,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        let mut rows = self.0.revisions(id, r).await?;
        for row in rows.iter_mut().filter(|x| x.seq.0 == 1) {
            let text = String::from_utf8(row.canonical_bytes.clone()).unwrap();
            let (from, to) = (
                format!("\"amount\":\"{ORIGINAL_AMOUNT}\""),
                format!("\"amount\":\"{TAMPERED_AMOUNT}\""),
            );
            row.canonical_bytes = text.replace(&from, &to).into_bytes();
        }
        Ok(rows)
    }
    async fn revisions_lenient(
        &self,
        id: &LedgerId,
        r: Range<u64>,
    ) -> Result<
        (
            Vec<RevisionRecord>,
            Vec<kyrbeis_ledger::domain::journal::RevisionSeq>,
        ),
        AppError,
    > {
        Ok((self.revisions(id, r).await?, Vec::new()))
    }
    async fn document_revisions(
        &self,
        ledger: &LedgerId,
        table: &TableName,
        doc: &kyrbeis_ledger::domain::journal::DocumentId,
    ) -> Result<Vec<RevisionRecord>, AppError> {
        let all = self.revisions(ledger, 0..u64::MAX).await?;
        Ok(all
            .into_iter()
            .filter(|r| &r.table == table && &r.document_id == doc)
            .collect())
    }
}

#[tokio::test]
async fn create_records_first_and_uses_the_prefix() {
    let (j, d) = (MemoryJournalStore::default(), MemoryDigestStore::default());
    let (reg, clock) = (
        MemorySandboxRegistry::default(),
        MemorySandboxClock::new(5_000),
    );
    let id = create_sandbox(&j, &d, &MemoryIds::default(), &clock, &reg, &Rows(1))
        .await
        .unwrap();
    assert!(id.as_str().starts_with(ID_PREFIX));
    assert_eq!(id.as_str(), "sandbox-ledger-1");
    assert_eq!(reg.ids(), vec![id.clone()]);
    assert!(reg.expired(5_001, 10).await.unwrap().contains(&id));
    assert_eq!(j.revisions(&id, 0..u64::MAX).await.unwrap().len(), 12);
    assert_eq!(
        kyrbeis_ledger::DigestStore::list(&d, &id)
            .await
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn tamper_mismatch_deletes_the_ledger_from_the_registry() {
    for rows in [0, 2] {
        let (j, d) = (MemoryJournalStore::default(), MemoryDigestStore::default());
        let (reg, clock) = (MemorySandboxRegistry::default(), MemorySandboxClock::new(1));
        let r = create_sandbox(&j, &d, &MemoryIds::default(), &clock, &reg, &Rows(rows)).await;
        assert_eq!(r, Err(SandboxError::TamperMismatch));
        assert!(reg.ids().is_empty());
    }
}

#[tokio::test]
async fn store_failure_is_reported_and_registry_cleaned() {
    let (j, d) = (MemoryJournalStore::default(), MemoryDigestStore::default());
    let (reg, clock) = (MemorySandboxRegistry::default(), MemorySandboxClock::new(1));
    let ids = MemoryIds::default();
    // The same generator state gives the same id, so the journal refuses it.
    create_sandbox(&j, &d, &ids, &clock, &reg, &Rows(1))
        .await
        .unwrap();
    let again = create_sandbox(&j, &d, &MemoryIds::default(), &clock, &reg, &Rows(1)).await;
    assert_eq!(again, Err(SandboxError::Store));
    assert!(reg.ids().is_empty());
}

#[tokio::test]
async fn verify_untampered_sandbox_is_clean_and_unknown_is_an_error() {
    let (j, d) = (MemoryJournalStore::default(), MemoryDigestStore::default());
    let (reg, clock) = (MemorySandboxRegistry::default(), MemorySandboxClock::new(1));
    let id = create_sandbox(&j, &d, &MemoryIds::default(), &clock, &reg, &Rows(1))
        .await
        .unwrap();
    let report = verify_sandbox(&j, &d, &clock, &id).await.unwrap();
    assert!(report.clean());
    let missing = LedgerId::new("sandbox-none".to_string());
    assert_eq!(
        verify_sandbox(&j, &d, &clock, &missing).await.unwrap_err(),
        VerifyError::Port(AppError::UnknownLedger)
    );
}

#[tokio::test]
async fn verify_reports_the_altered_revision() {
    let (m, d) = (MemoryJournalStore::default(), MemoryDigestStore::default());
    let (reg, clock) = (MemorySandboxRegistry::default(), MemorySandboxClock::new(1));
    let id = create_sandbox(&m, &d, &MemoryIds::default(), &clock, &reg, &Rows(1))
        .await
        .unwrap();
    let altered = AlteredJournal(m);
    let report = verify_sandbox(&altered, &d, &clock, &id).await.unwrap();
    assert!(!report.clean());
    assert!(
        report
            .findings
            .iter()
            .any(|f| matches!(f, TamperFinding::RevisionAltered { seq, .. } if seq.0 == 1))
    );
}
