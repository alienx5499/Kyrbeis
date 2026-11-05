//! Stale versions conflict on the memory anchor store.
use kyrbeis_anchoring::app::memory::store::MemoryAnchorStore;
use kyrbeis_anchoring::app::ports::AnchorStore;
use kyrbeis_anchoring::domain::anchor::Anchor;
use kyrbeis_anchoring::domain::state::AnchorState;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::{DigestId, JournalError, LedgerId};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

const CONFLICT: AppError = AppError::Journal(JournalError::VersionConflict);

fn config() -> ProptestConfig {
    ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/regressions/props_store.txt",
        ))),
        ..ProptestConfig::default()
    }
}

fn anchor(id: String, root: [u8; 32], version: u64, attempts: u32) -> Anchor {
    Anchor {
        digest_id: DigestId::new(id),
        ledger: LedgerId::new("acme".to_string()),
        root,
        state: AnchorState::Requested,
        version,
        attempts,
        requested_at: 10,
        submitted_at: None,
        last_error: None,
    }
}

proptest! {
    #![proptest_config(config())]

    // Feature: anchoring, Property 11: Stale versions conflict
    // proves ANC-12.3
    #[test]
    fn stale_versions_conflict(
        id in "[a-z0-9-]{1,12}",
        root in any::<[u8; 32]>(),
        stored_version in 0u64..1000,
        attempts in 0u32..12,
        stale in any::<u64>(),
        new_attempts in 0u32..12,
        new_version in any::<u64>(),
    ) {
        prop_assume!(stale != stored_version);
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        rt.block_on(async {
            let s = MemoryAnchorStore::new();
            // Same attempts as `current`, so a stored_version of 0 needs no update.
            let first = anchor(id.clone(), root, 0, attempts);
            s.save(&first, None).await.unwrap();
            let current = anchor(id, root, stored_version, attempts);
            if stored_version > 0 {
                s.save(&current, Some(0)).await.unwrap();
            }
            let before = s.get(&current.digest_id).await.unwrap();
            prop_assert_eq!(before.as_ref(), Some(&current));

            let mut changed = current.clone();
            changed.attempts = new_attempts.wrapping_add(1000);
            changed.version = new_version;
            prop_assert_eq!(s.save(&changed, Some(stale)).await, Err(CONFLICT));
            prop_assert_eq!(s.get(&current.digest_id).await.unwrap(), before.clone());

            let mut fresh = changed.clone();
            fresh.version = 0;
            prop_assert_eq!(s.save(&fresh, None).await, Err(CONFLICT));
            prop_assert_eq!(s.get(&current.digest_id).await.unwrap(), before);
            Ok(())
        })?;
    }
}
