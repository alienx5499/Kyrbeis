// proves S2.1, S2.2: the real side and the sandbox side answer a read through
// the one `LedgerReads` trait, so they cannot answer the same input differently.
use kyrbeis_api::backend::LedgerReads;
use kyrbeis_api::memory_sandbox::MemorySandbox;
use kyrbeis_api::memory_wiring::MemoryWiring;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::{JournalError, LedgerId};

const BAD_TABLE: &str = "Not A Table!";
const GOOD_TABLE: &str = "invoices";
const GOOD_DOC: &str = "6f1c1f0e-0000-4000-8000-000000000001";

/// Every read that takes a table or document name, on one ledger id.
async fn validation_case(reads: &dyn LedgerReads) -> Vec<String> {
    let ledger = LedgerId::new("books".to_string());
    let mut out = Vec::new();
    out.push(format!(
        "{:?}",
        reads.get_document(&ledger, BAD_TABLE, GOOD_DOC).await
    ));
    out.push(format!(
        "{:?}",
        reads.get_history(&ledger, BAD_TABLE, GOOD_DOC).await
    ));
    out.push(format!(
        "{:?}",
        reads.get_document(&ledger, GOOD_TABLE, "not-a-uuid").await
    ));
    out.push(format!(
        "{:?}",
        reads.get_history(&ledger, GOOD_TABLE, "not-a-uuid").await
    ));
    out
}

#[tokio::test]
async fn sandbox_and_backend_share_reads() {
    let real = validation_case(&MemoryWiring::new()).await;
    let sandbox = validation_case(&MemorySandbox::new()).await;
    assert_eq!(
        real, sandbox,
        "the two sides answer the same input differently"
    );
    let invalid = AppError::Journal(JournalError::InvalidTableName);
    assert_eq!(real[0], format!("Err({invalid:?})"));
}
