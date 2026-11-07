//! Example tests for each row of the `agree` table.

use kyrbeis_anchoring::domain::state::BlockHeader;
use kyrbeis_btc_headers::agree::agree;
use kyrbeis_btc_headers::error::HeaderError;
use kyrbeis_ledger::AppError;

fn hdr(n: u8) -> BlockHeader {
    BlockHeader {
        merkle_root: [n; 32],
        block_hash: [n.wrapping_add(1); 32],
    }
}

fn err() -> AppError {
    AppError::Store("down".to_string())
}

// proves HDR-5.7
#[test]
fn first_error_is_source_failed() {
    assert_eq!(
        agree(Err(err()), Ok(Some(hdr(1)))),
        Err(HeaderError::SourceFailed)
    );
    assert_eq!(agree(Err(err()), Ok(None)), Err(HeaderError::SourceFailed));
    assert_eq!(
        agree(Err(err()), Err(err())),
        Err(HeaderError::SourceFailed)
    );
}

// proves HDR-5.7
#[test]
fn second_error_is_source_failed() {
    assert_eq!(
        agree(Ok(Some(hdr(1))), Err(err())),
        Err(HeaderError::SourceFailed)
    );
    assert_eq!(agree(Ok(None), Err(err())), Err(HeaderError::SourceFailed));
}

// proves HDR-5.3
#[test]
fn both_none_is_none() {
    assert_eq!(agree(Ok(None), Ok(None)), Ok(None));
}

// proves HDR-5.2
#[test]
fn equal_headers_agree() {
    assert_eq!(agree(Ok(Some(hdr(1))), Ok(Some(hdr(1)))), Ok(Some(hdr(1))));
}

// proves HDR-5.4
#[test]
fn different_headers_disagree() {
    assert_eq!(
        agree(Ok(Some(hdr(1))), Ok(Some(hdr(2)))),
        Err(HeaderError::Disagreement)
    );
    let mut other = hdr(1);
    other.block_hash = [9; 32];
    assert_eq!(
        agree(Ok(Some(hdr(1))), Ok(Some(other))),
        Err(HeaderError::Disagreement)
    );
}

// proves HDR-5.5
#[test]
fn some_versus_none_disagrees_both_ways() {
    assert_eq!(
        agree(Ok(Some(hdr(1))), Ok(None)),
        Err(HeaderError::Disagreement)
    );
    assert_eq!(
        agree(Ok(None), Ok(Some(hdr(1)))),
        Err(HeaderError::Disagreement)
    );
}
