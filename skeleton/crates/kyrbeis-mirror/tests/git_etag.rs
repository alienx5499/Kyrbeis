//! Conditional reads: `GitMirror` keeps each file's ETag and sends
//! `If-None-Match`, so an unchanged file costs a 304 that GitHub does not count
//! against the rate limit, and a changed file is read again.
use crate::common::entry;
use crate::git_stub::{LINE, OTS1, contents, line_file, mirror};
use crate::stub::Reply;
use kyrbeis_anchoring::app::mirror::Mirror;
use kyrbeis_ledger::domain::journal::LedgerId;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

fn conditional(heads: &[String]) -> Vec<bool> {
    heads
        .iter()
        .map(|h| h.to_ascii_lowercase().contains("if-none-match:"))
        .collect()
}

#[tokio::test]
async fn unchanged_files_are_revalidated_and_reused() {
    let line = line_file(&[entry("led", 1, 1, None)]);
    let s = crate::stub::start(move |m, p, _| match (m, p) {
        ("GET", LINE) => contents("sha1", line.as_bytes()).with_etag("\"l1\""),
        ("GET", OTS1) => contents("sha2", &[7, 7]).with_etag("\"o1\""),
        _ => Reply::status(404),
    })
    .await;
    let m = mirror(&s.url, 2000, 100_000);
    let led = LedgerId::new("led".to_string());
    let first = m.entries(&led).await.unwrap();
    let second = m.entries(&led).await.unwrap();
    assert_eq!(first, second, "a 304 answers with the kept copy");
    assert_eq!(second[0].ots.as_deref(), Some(&[7u8, 7][..]));
    let heads = s.heads.lock().unwrap().clone();
    assert_eq!(conditional(&heads), [false, false, true, true]);
    assert!(heads[2].contains("\"l1\"") && heads[3].contains("\"o1\""));
}

#[tokio::test]
async fn a_changed_file_is_read_again() {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let s = crate::stub::start(move |m, p, _| match (m, p) {
        ("GET", LINE) => {
            let n = seen.fetch_add(1, Ordering::SeqCst) + 1;
            let es: Vec<_> = (1..=n as u64).map(|k| entry("led", k, 1, None)).collect();
            contents("sha", line_file(&es).as_bytes()).with_etag(&format!("\"v{n}\""))
        }
        _ => Reply::status(404),
    })
    .await;
    let m = mirror(&s.url, 2000, 100_000);
    let led = LedgerId::new("led".to_string());
    assert_eq!(m.entries(&led).await.unwrap().len(), 1);
    assert_eq!(m.entries(&led).await.unwrap().len(), 2);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}
