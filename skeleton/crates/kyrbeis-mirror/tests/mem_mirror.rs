//! MemoryMirror examples. proves MIR-2.4, MIR-1.1

mod common;

use common::{apply, entry};
use kyrbeis_anchoring::app::mirror::Mirror;
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_mirror::memory::MemoryMirror;

fn id(s: &str) -> LedgerId {
    LedgerId::new(s.to_string())
}

#[tokio::test]
async fn append_then_read_back() {
    let m = MemoryMirror::new();
    let e = entry("books", 3, 1, Some(vec![7]));
    m.publish(&e).await.unwrap();
    assert_eq!(m.entries(&id("books")).await.unwrap(), vec![e]);
}

#[tokio::test]
async fn unknown_ledger_is_empty() {
    let m = MemoryMirror::new();
    assert!(m.entries(&id("none")).await.unwrap().is_empty());
}

#[tokio::test]
async fn entries_are_ascending() {
    let m = MemoryMirror::new();
    for n in [1, 4, 9] {
        m.publish(&entry("books", n, 1, None)).await.unwrap();
    }
    let sizes: Vec<u64> = m
        .entries(&id("books"))
        .await
        .unwrap()
        .iter()
        .map(|e| e.tree_size)
        .collect();
    assert_eq!(sizes, vec![1, 4, 9]);
}

#[tokio::test]
async fn ledgers_are_kept_apart() {
    let m = MemoryMirror::new();
    m.publish(&entry("a", 5, 1, None)).await.unwrap();
    // A smaller size in another ledger is not stale there.
    m.publish(&entry("b", 2, 2, None)).await.unwrap();
    assert_eq!(
        m.entries(&id("a")).await.unwrap(),
        vec![entry("a", 5, 1, None)]
    );
    assert_eq!(
        m.entries(&id("b")).await.unwrap(),
        vec![entry("b", 2, 2, None)]
    );
}

#[tokio::test]
async fn stale_size_is_refused_and_nothing_changes() {
    let m = MemoryMirror::new();
    m.publish(&entry("books", 5, 1, None)).await.unwrap();
    let before = m.entries(&id("books")).await.unwrap();
    let r = m.publish(&entry("books", 4, 2, None)).await;
    assert_eq!(
        r,
        Err(AppError::Store("mirror entry is not an append".to_string()))
    );
    assert_eq!(m.entries(&id("books")).await.unwrap(), before);
}

#[tokio::test]
async fn identical_republish_changes_nothing() {
    let m = MemoryMirror::new();
    let e = entry("books", 5, 1, Some(vec![1]));
    m.publish(&e).await.unwrap();
    m.publish(&e).await.unwrap();
    assert_eq!(m.entries(&id("books")).await.unwrap(), vec![e]);
}

#[tokio::test]
async fn proof_can_be_added_later() {
    let m = MemoryMirror::new();
    m.publish(&entry("books", 5, 1, None)).await.unwrap();
    m.publish(&entry("books", 8, 2, None)).await.unwrap();
    m.publish(&entry("books", 5, 1, Some(vec![9])))
        .await
        .unwrap();
    let got = m.entries(&id("books")).await.unwrap();
    assert_eq!(
        got,
        vec![
            entry("books", 5, 1, Some(vec![9])),
            entry("books", 8, 2, None)
        ]
    );
}

#[tokio::test]
async fn conflicting_is_refused_and_nothing_changes() {
    let m = MemoryMirror::new();
    m.publish(&entry("books", 5, 1, Some(vec![1])))
        .await
        .unwrap();
    let before = m.entries(&id("books")).await.unwrap();
    for bad in [
        entry("books", 5, 2, Some(vec![1])),
        entry("books", 5, 1, Some(vec![2])),
        entry("books", 5, 1, None),
    ] {
        let r = m.publish(&bad).await;
        assert_eq!(
            r,
            Err(AppError::Store(
                "mirror entry conflicts with existing entry".to_string()
            ))
        );
    }
    assert_eq!(m.entries(&id("books")).await.unwrap(), before);
}

#[tokio::test]
async fn bad_ledger_names_are_refused() {
    let m = MemoryMirror::new();
    for name in ["", "a/b", "..", "x.jsonl"] {
        assert!(m.publish(&entry(name, 1, 1, None)).await.is_err());
    }
    assert!(m.entries(&id("a/b")).await.is_err());
}

#[tokio::test]
async fn matches_reference_model_on_a_mixed_sequence() {
    let m = MemoryMirror::new();
    let mut model = Vec::new();
    let seq = [
        entry("books", 2, 1, None),
        entry("books", 2, 1, Some(vec![3])),
        entry("books", 1, 1, None),
        entry("books", 2, 9, None),
        entry("books", 6, 4, None),
        entry("books", 6, 4, None),
    ];
    for e in &seq {
        let got = m.publish(e).await;
        let want = apply(&mut model, e);
        assert_eq!(got.is_ok(), want.is_ok());
        assert_eq!(m.entries(&id("books")).await.unwrap(), model);
    }
}
