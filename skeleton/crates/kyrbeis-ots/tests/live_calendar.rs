//! Calendar client against the real public pools (ANC-10, ANC-16.6).
//!
//! Run by hand with `cargo test -p kyrbeis-ots --features http --test it_http live_calendar:: -- --ignored`.
//! These tests never assert confirmation: a fresh submission is normally still pending.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use kyrbeis_ots::calendar::Calendar;
use kyrbeis_ots::client::CalendarClient;
use kyrbeis_ots::limits::MAX_TOTAL_SIZE;
use kyrbeis_ots::parse::parse;
use sha2::{Digest, Sha256};

/// A root no one has submitted before: the hash of the current time in nanoseconds.
fn fresh_root() -> [u8; 32] {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    Sha256::digest(format!("kyrbeis live_calendar {nanos}").as_bytes()).into()
}

fn client() -> CalendarClient {
    CalendarClient::with_defaults(Duration::from_secs(20), MAX_TOTAL_SIZE).expect("client")
}

#[tokio::test(flavor = "current_thread")]
#[ignore = "needs the live network; run by hand as the file comment shows"]
async fn submit_to_default_pools_returns_a_receipt() {
    let receipts = client()
        .submit(&fresh_root())
        .await
        .expect("at least one calendar answers");
    assert!(!receipts.is_empty());
    assert!(receipts.iter().all(|r| r.calendar.starts_with("https://")));
}

#[tokio::test(flavor = "current_thread")]
#[ignore = "needs the live network; run by hand as the file comment shows"]
async fn upgrade_shortly_after_submit_is_ok_and_never_asserts_confirmation() {
    let client = client();
    let root = fresh_root();
    let receipts = client
        .submit(&root)
        .await
        .expect("at least one calendar answers");
    tokio::time::sleep(Duration::from_secs(5)).await;
    for receipt in &receipts {
        match client.upgrade(&root, receipt).await {
            // Still pending at the calendar: the normal answer this soon.
            Ok(None) => {}
            // Upgraded bytes must at least parse; they are not confirmation.
            Ok(Some(bytes)) => {
                parse(&bytes).expect("upgraded bytes parse");
            }
            Err(e) => panic!("upgrade failed: {e}"),
        }
    }
}
