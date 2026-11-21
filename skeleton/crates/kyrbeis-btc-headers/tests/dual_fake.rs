//! DualSourceHeaders with in-test sources: both asked, a then b (HDR-4.1, 5.1, 5.6).

use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::ports::BitcoinHeaders;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_btc_headers::dual::DualSourceHeaders;
use kyrbeis_btc_headers::source::HeaderSource;
use kyrbeis_ledger::AppError;
use std::sync::{Arc, Mutex};

type Log = Arc<Mutex<Vec<(&'static str, u64)>>>;

struct Fake {
    name: &'static str,
    answer: Result<Option<BlockHeader>, AppError>,
    log: Log,
}

impl HeaderSource for Fake {
    async fn header(&self, h: u64) -> Result<Option<BlockHeader>, AppError> {
        self.log.lock().unwrap().push((self.name, h));
        self.answer.clone()
    }
}

fn hdr(n: u8) -> BlockHeader {
    BlockHeader {
        merkle_root: [n; 32],
        block_hash: [n.wrapping_add(1); 32],
    }
}

fn dual(
    a: Result<Option<BlockHeader>, AppError>,
    b: Result<Option<BlockHeader>, AppError>,
) -> (DualSourceHeaders<Fake, Fake>, Log) {
    let log: Log = Arc::default();
    let fa = Fake {
        name: "a",
        answer: a,
        log: log.clone(),
    };
    let fb = Fake {
        name: "b",
        answer: b,
        log: log.clone(),
    };
    (DualSourceHeaders::new(fa, fb), log)
}

#[tokio::test]
async fn both_asked_in_order_a_then_b() {
    let (d, log) = dual(Ok(Some(hdr(1))), Ok(Some(hdr(1))));
    assert_eq!(d.header(7).await.unwrap(), Some(hdr(1)));
    assert_eq!(*log.lock().unwrap(), vec![("a", 7), ("b", 7)]);
}

#[tokio::test]
async fn failing_a_still_asks_b() {
    let (d, log) = dual(Err(AppError::Store("x".into())), Ok(Some(hdr(1))));
    let e = d.header(3).await.unwrap_err();
    assert_eq!(
        e,
        AnchoringError::HeaderSource {
            source: "A",
            kind: "header source failed".to_string()
        }
    );
    assert_eq!(*log.lock().unwrap(), vec![("a", 3), ("b", 3)]);
}

#[tokio::test]
async fn one_missing_is_disagreement_not_a_single_answer() {
    let (d, log) = dual(Ok(Some(hdr(1))), Ok(None));
    let e = d.header(5).await.unwrap_err();
    assert_eq!(e, AnchoringError::HeaderDisagreement);
    assert_eq!(log.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn both_missing_is_none() {
    let (d, _) = dual(Ok(None), Ok(None));
    assert_eq!(d.header(9).await.unwrap(), None);
}
