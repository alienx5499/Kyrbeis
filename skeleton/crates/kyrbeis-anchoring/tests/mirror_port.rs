//! Mirror port (MIR-1.1, MIR-1.2, MIR-1.3, HDR-1.5), exercised through an
//! in-test fake.
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::{DigestId, LedgerId};
use std::sync::Mutex;

const FIXED: &str = "mirror unavailable";

#[derive(Default)]
struct FakeMirror {
    rows: Mutex<Vec<MirrorEntry>>,
    broken: bool,
}

impl Mirror for FakeMirror {
    async fn publish(&self, entry: &MirrorEntry) -> Result<(), AppError> {
        if self.broken {
            return Err(AppError::Store(FIXED.to_string()));
        }
        self.rows.lock().unwrap().push(entry.clone());
        Ok(())
    }

    async fn entries(&self, ledger: &LedgerId) -> Result<Vec<MirrorEntry>, AppError> {
        if self.broken {
            return Err(AppError::Store(FIXED.to_string()));
        }
        let mut v: Vec<MirrorEntry> = self
            .rows
            .lock()
            .unwrap()
            .iter()
            .filter(|e| &e.ledger == ledger)
            .cloned()
            .collect();
        v.sort_by_key(|e| e.tree_size);
        Ok(v)
    }
}

fn entry(ledger: &str, size: u64, ots: Option<Vec<u8>>) -> MirrorEntry {
    MirrorEntry {
        ledger: LedgerId::new(ledger.to_string()),
        digest_id: DigestId::new(format!("d{size}")),
        tree_size: size,
        root: [size as u8; 32],
        issued_at: "2026-01-01T00:00:00Z".to_string(),
        ots,
    }
}

#[tokio::test]
async fn entries_come_back_ascending_by_tree_size() {
    // proves MIR-1.1, MIR-1.2
    let m = FakeMirror::default();
    for s in [5, 2, 9] {
        m.publish(&entry("a", s, None)).await.unwrap();
    }
    m.publish(&entry("b", 1, None)).await.unwrap();
    let got = m.entries(&LedgerId::new("a".to_string())).await.unwrap();
    let sizes: Vec<u64> = got.iter().map(|e| e.tree_size).collect();
    assert_eq!(sizes, vec![2, 5, 9]);
}

#[tokio::test]
async fn entry_keeps_optional_ots_bytes() {
    // proves MIR-1.1
    let m = FakeMirror::default();
    m.publish(&entry("a", 1, Some(vec![1, 2, 3])))
        .await
        .unwrap();
    let got = m.entries(&LedgerId::new("a".to_string())).await.unwrap();
    assert_eq!(got[0].ots, Some(vec![1, 2, 3]));
}

#[tokio::test]
async fn failures_are_store_errors_with_fixed_text() {
    // proves MIR-1.3
    let m = FakeMirror {
        broken: true,
        ..Default::default()
    };
    let e = m.publish(&entry("a", 1, None)).await.unwrap_err();
    assert!(matches!(&e, AppError::Store(t) if t == FIXED));
    let e = m
        .entries(&LedgerId::new("a".to_string()))
        .await
        .unwrap_err();
    assert!(matches!(&e, AppError::Store(t) if t == FIXED));
}
