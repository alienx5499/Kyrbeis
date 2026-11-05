//! Memory outbox, headers, calendar and clock (ANC-12.2).
use kyrbeis_anchoring::app::memory::calendar::MemoryCalendar;
use kyrbeis_anchoring::app::memory::clock::ManualClock;
use kyrbeis_anchoring::app::memory::headers::MemoryHeaders;
use kyrbeis_anchoring::app::memory::outbox::MemoryAnchorOutbox;
use kyrbeis_anchoring::app::ports::{AnchorOutbox, BitcoinHeaders};
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_anchoring::domain::time::parse_utc;
use kyrbeis_ledger::Clock;
use kyrbeis_ledger::domain::journal::{Digest, DigestId, LedgerId, RevisionSeq};
use kyrbeis_ots::calendar::Calendar;
use kyrbeis_ots::error::OtsError;
use kyrbeis_ots::proof::Receipt;

fn digest(n: u64) -> Digest {
    Digest {
        tip_seq: RevisionSeq(n),
        tree_size: n + 1,
        root: [n as u8; 32],
        issued_at: "2026-01-01T00:00:00Z".to_string(),
    }
}

#[tokio::test]
async fn outbox_assigns_increasing_ids_and_ack_hides_work() {
    let o = MemoryAnchorOutbox::new();
    let ledger = LedgerId::new("acme".to_string());
    let a = o.push(&ledger, &DigestId::new("d-1".to_string()), &digest(0));
    let b = o.push(&ledger, &DigestId::new("d-2".to_string()), &digest(1));
    assert!(b > a);
    let work = o.poll(10).await.unwrap();
    assert_eq!(work.len(), 2);
    assert_eq!(work[0].outbox_id, a);
    assert_eq!(work[0].digest_id.as_str(), "d-1");
    assert_eq!(work[1].digest, digest(1));
    assert_eq!(o.poll(1).await.unwrap().len(), 1);
    o.ack(a).await.unwrap();
    o.ack(a).await.unwrap();
    let left = o.poll(10).await.unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].outbox_id, b);
    assert!(o.is_acked(a));
    assert!(!o.is_acked(b));
}

#[tokio::test]
async fn headers_return_set_value_or_none() {
    let h = MemoryHeaders::new();
    assert_eq!(h.header(7).await.unwrap(), None);
    let hd = BlockHeader {
        merkle_root: [1; 32],
        block_hash: [2; 32],
    };
    h.set(7, hd);
    assert_eq!(h.header(7).await.unwrap(), Some(hd));
    assert_eq!(h.header(8).await.unwrap(), None);
}

fn receipt() -> Receipt {
    Receipt {
        calendar: "https://c.example".to_string(),
        bytes: vec![9, 9],
    }
}

#[tokio::test]
async fn calendar_serves_given_bytes_and_fails_once_on_request() {
    let c = MemoryCalendar::new(vec![receipt()], Some(vec![5, 6]));
    assert_eq!(c.submit(&[0; 32]).await.unwrap(), vec![receipt()]);
    assert_eq!(
        c.upgrade(&[0; 32], &receipt()).await.unwrap(),
        Some(vec![5, 6])
    );
    c.fail_next();
    assert_eq!(c.submit(&[0; 32]).await, Err(OtsError::Calendar));
    assert_eq!(c.submit(&[0; 32]).await.unwrap(), vec![receipt()]);
    c.fail_next();
    assert_eq!(
        c.upgrade(&[0; 32], &receipt()).await,
        Err(OtsError::Calendar)
    );
    assert!(c.upgrade(&[0; 32], &receipt()).await.unwrap().is_some());
}

#[tokio::test]
async fn calendar_without_upgrade_bytes_returns_none() {
    let c = MemoryCalendar::new(vec![receipt()], None);
    assert_eq!(c.upgrade(&[0; 32], &receipt()).await.unwrap(), None);
}

#[test]
fn manual_clock_sets_and_advances() {
    let c = ManualClock::new(1_000);
    assert_eq!(c.epoch(), 1_000);
    c.advance(30);
    assert_eq!(c.epoch(), 1_030);
    c.set(1_767_225_600);
    assert_eq!(c.now(), "2026-01-01T00:00:00Z");
    c.advance(86_400 + 3_661);
    assert_eq!(c.now(), "2026-01-02T01:01:01Z");
    assert_eq!(parse_utc(&c.now()), Ok(c.epoch()));
}
