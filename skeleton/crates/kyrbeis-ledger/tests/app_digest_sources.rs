// The issued digest takes its time and id from the ports, not from anywhere else (H8.6).
use crate::app_commands_support::*;
use kyrbeis_ledger::app::{Clock, DigestStore, IdGenerator};

struct FixedClock;

impl Clock for FixedClock {
    fn now(&self) -> String {
        "2031-02-03T04:05:06Z".to_string()
    }
}

struct FixedIds;

impl IdGenerator for FixedIds {
    fn ledger_id(&self) -> LedgerId {
        LedgerId::new("ledger-fixed".to_string())
    }
    fn digest_id(&self) -> DigestId {
        DigestId::new("digest-fixed".to_string())
    }
}

// proves H8.6: the digest carries the clock's time and the generator's id.
#[tokio::test]
async fn issue_digest_uses_clock_and_id_generator() {
    let w = world();
    let ledger = create_ledger(&w.store, &FixedIds, CreateLedger { name: "x".into() })
        .await
        .expect("ledger");
    assert_eq!(ledger.as_str(), "ledger-fixed");
    create_table(
        &w.store,
        CreateTable {
            ledger: ledger.clone(),
            name: "invoices".into(),
        },
    )
    .await
    .expect("table");
    commit(&w, &ledger, vec![put("invoices")])
        .await
        .expect("commit");
    let id = issue_digest(
        &w.store,
        &w.digests,
        &FixedClock,
        &FixedIds,
        IssueDigest {
            ledger: ledger.clone(),
        },
    )
    .await
    .expect("digest");
    assert_eq!(id.as_str(), "digest-fixed");
    let stored = w
        .digests
        .get(&ledger, &id)
        .await
        .expect("get")
        .expect("present");
    assert_eq!(stored.issued_at, "2031-02-03T04:05:06Z");
}
