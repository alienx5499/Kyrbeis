//! CachedHeaders keeps only headers with 6 confirmations, and only so many.

use kyrbeis_anchoring::app::error::AnchoringError;
use kyrbeis_anchoring::app::ports::BitcoinHeaders;
use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_btc_headers::cache::CachedHeaders;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// A chain of `tip + 1` blocks that counts how often each height is asked.
#[derive(Default)]
struct Chain {
    tip: Mutex<Option<u64>>,
    asked: Mutex<BTreeMap<u64, u32>>,
}

impl Chain {
    fn up_to(tip: u64) -> Self {
        Self {
            tip: Mutex::new(Some(tip)),
            ..Self::default()
        }
    }
    fn asked(&self, h: u64) -> u32 {
        self.asked.lock().unwrap().get(&h).copied().unwrap_or(0)
    }
}

fn hdr(h: u64) -> BlockHeader {
    BlockHeader {
        merkle_root: [h as u8; 32],
        block_hash: [h as u8 ^ 0xff; 32],
    }
}

impl BitcoinHeaders for &Chain {
    async fn header(&self, h: u64) -> Result<Option<BlockHeader>, AnchoringError> {
        *self.asked.lock().unwrap().entry(h).or_default() += 1;
        match *self.tip.lock().unwrap() {
            None => Err(AnchoringError::HeaderUnavailable),
            Some(tip) => Ok((h <= tip).then(|| hdr(h))),
        }
    }
}

#[tokio::test]
async fn header_with_six_confirmations_is_fetched_once() {
    let chain = Chain::up_to(105);
    let c = CachedHeaders::new(&chain, 8);
    assert_eq!(c.header(100).await.unwrap(), Some(hdr(100)));
    assert_eq!(c.header(100).await.unwrap(), Some(hdr(100)));
    assert_eq!(chain.asked(100), 1);
}

#[tokio::test]
async fn header_with_five_confirmations_is_fetched_every_time() {
    let chain = Chain::up_to(104);
    let c = CachedHeaders::new(&chain, 8);
    assert_eq!(c.header(100).await.unwrap(), Some(hdr(100)));
    assert_eq!(c.header(100).await.unwrap(), Some(hdr(100)));
    assert_eq!(chain.asked(100), 2);
}

#[tokio::test]
async fn missing_blocks_and_errors_are_not_kept() {
    let chain = Chain::up_to(10);
    let c = CachedHeaders::new(&chain, 8);
    assert_eq!(c.header(50).await.unwrap(), None);
    assert_eq!(c.header(50).await.unwrap(), None);
    assert_eq!(chain.asked(50), 2);
    *chain.tip.lock().unwrap() = None;
    assert!(c.header(3).await.is_err());
    *chain.tip.lock().unwrap() = Some(10);
    assert_eq!(c.header(3).await.unwrap(), Some(hdr(3)));
}

#[tokio::test]
async fn cache_is_bounded_and_drops_the_lowest_height() {
    let chain = Chain::up_to(100);
    let c = CachedHeaders::new(&chain, 2);
    for h in [10, 20, 30] {
        c.header(h).await.unwrap();
    }
    for h in [20, 30, 10] {
        c.header(h).await.unwrap();
    }
    assert_eq!(chain.asked(10), 2);
    assert_eq!(chain.asked(20), 1);
    assert_eq!(chain.asked(30), 1);
}
