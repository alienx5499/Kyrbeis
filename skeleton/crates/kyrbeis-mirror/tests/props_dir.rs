//! DirMirror tests. Examples now; properties 9.4 to 9.8 add below.
//! proves MIR-2.1, MIR-2.2, MIR-3.1, MIR-3.2, MIR-3.3, MIR-4.1, MIR-4.4
use crate::common::{entry, snapshot_dir};
use kyrbeis_anchoring::app::mirror::Mirror;
use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_mirror::dir::DirMirror;
use kyrbeis_mirror::fs_atomic::Durability;

fn id(s: &str) -> LedgerId {
    LedgerId::new(s.to_string())
}

#[tokio::test]
async fn round_trip() {
    let d = tempfile::tempdir().unwrap();
    let m = DirMirror::new(d.path());
    let es = vec![
        entry("books", 2, 1, Some(vec![9, 8])),
        entry("books", 5, 2, None),
    ];
    for e in &es {
        m.publish(e).await.unwrap();
    }
    assert_eq!(m.entries(&id("books")).await.unwrap(), es);
    assert!(m.entries(&id("none")).await.unwrap().is_empty());
}

#[tokio::test]
async fn files_layout_and_lowercase_hex() {
    let d = tempfile::tempdir().unwrap();
    let m = DirMirror::new(d.path());
    let mut e = entry("books", 4, 0xAB, Some(vec![1, 2, 3]));
    e.root = [0xAB; 32];
    m.publish(&e).await.unwrap();
    let snap = snapshot_dir(d.path());
    let names: Vec<&str> = snap.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, vec!["books.jsonl", "books/4.ots"]);
    assert_eq!(snap[1].1, vec![1, 2, 3]);
    let line = String::from_utf8(snap[0].1.clone()).unwrap();
    assert!(line.ends_with('\n') && line.matches('\n').count() == 1);
    assert!(line.contains(&"ab".repeat(32)));
    assert!(!line.contains("AB"));
}

#[tokio::test]
async fn orphan_proof_is_allowed_but_never_a_line_without_proof() {
    let d = tempfile::tempdir().unwrap();
    // Simulated crash after the proof write: orphan .ots, no line.
    std::fs::create_dir_all(d.path().join("books")).unwrap();
    std::fs::write(d.path().join("books/3.ots"), [5u8]).unwrap();
    let m = DirMirror::new(d.path());
    assert!(m.entries(&id("books")).await.unwrap().is_empty());
    // Retry with the same entry succeeds and overwrites the orphan.
    let e = entry("books", 3, 1, Some(vec![6]));
    m.publish(&e).await.unwrap();
    assert_eq!(m.entries(&id("books")).await.unwrap(), vec![e]);
    // Every line has its proof file when published with one.
    let snap = snapshot_dir(d.path());
    assert!(
        snap.iter()
            .any(|(n, b)| n == "books/3.ots" && *b == vec![6])
    );
}

#[tokio::test]
async fn unreadable_line_file_errors_and_writes_no_proof() {
    let d = tempfile::tempdir().unwrap();
    // A directory at the line file path makes the read fail.
    std::fs::create_dir_all(d.path().join("books.jsonl")).unwrap();
    let m = DirMirror::new(d.path());
    // Reading books.jsonl as a file fails first, so nothing is written.
    assert!(
        m.publish(&entry("books", 1, 1, Some(vec![1])))
            .await
            .is_err()
    );
    assert!(!d.path().join("books/1.ots").exists());
}

#[tokio::test]
async fn proof_added_later_changes_only_the_ots_file() {
    let d = tempfile::tempdir().unwrap();
    let m = DirMirror::new(d.path());
    m.publish(&entry("books", 1, 1, None)).await.unwrap();
    m.publish(&entry("books", 2, 2, None)).await.unwrap();
    let before = snapshot_dir(d.path());
    m.publish(&entry("books", 1, 1, Some(vec![4])))
        .await
        .unwrap();
    let after = snapshot_dir(d.path());
    assert_eq!(after.len(), before.len() + 1);
    for (n, b) in &before {
        assert!(after.contains(&(n.clone(), b.clone())), "{n} changed");
    }
    assert_eq!(m.entries(&id("books")).await.unwrap()[0].ots, Some(vec![4]));
}

#[tokio::test]
async fn repeat_publish_changes_nothing() {
    let d = tempfile::tempdir().unwrap();
    let m = DirMirror::new(d.path());
    let e = entry("books", 1, 1, Some(vec![1]));
    m.publish(&e).await.unwrap();
    let before = snapshot_dir(d.path());
    m.publish(&e).await.unwrap();
    assert_eq!(snapshot_dir(d.path()), before);
}

#[tokio::test]
async fn stale_and_conflicting_are_refused_with_files_identical() {
    let d = tempfile::tempdir().unwrap();
    let m = DirMirror::new(d.path());
    m.publish(&entry("books", 3, 1, Some(vec![1])))
        .await
        .unwrap();
    m.publish(&entry("books", 6, 2, None)).await.unwrap();
    let before = snapshot_dir(d.path());
    // stale size
    assert!(
        m.publish(&entry("books", 4, 1, Some(vec![2])))
            .await
            .is_err()
    );
    // same size, different root
    assert!(m.publish(&entry("books", 6, 9, None)).await.is_err());
    // same size, proof replaced
    assert!(
        m.publish(&entry("books", 3, 1, Some(vec![7])))
            .await
            .is_err()
    );
    // same size, proof removed
    assert!(m.publish(&entry("books", 3, 1, None)).await.is_err());
    assert_eq!(snapshot_dir(d.path()), before);
}

#[tokio::test]
async fn bad_stored_line_makes_entries_and_publish_error() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("books.jsonl"), "not json\n").unwrap();
    let m = DirMirror::new(d.path());
    assert!(m.entries(&id("books")).await.is_err());
    let before = snapshot_dir(d.path());
    assert!(m.publish(&entry("books", 1, 1, None)).await.is_err());
    assert_eq!(snapshot_dir(d.path()), before);
}

#[tokio::test]
async fn bad_ledger_names_are_refused() {
    let d = tempfile::tempdir().unwrap();
    let m = DirMirror::new(d.path());
    for bad in ["a.jsonl", "..", "x/y", ""] {
        assert!(m.publish(&entry(bad, 1, 1, None)).await.is_err());
        assert!(m.entries(&id(bad)).await.is_err());
    }
    assert!(snapshot_dir(d.path()).is_empty());
}

// A plain mirror flushes every write to disk; only tests opt out, through `unsynced`.
#[test]
fn a_new_dir_mirror_is_durable_by_default() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(DirMirror::new(d.path()).durability(), Durability::Synced);
    assert_eq!(
        DirMirror::unsynced(d.path()).durability(),
        Durability::Unsynced
    );
}
