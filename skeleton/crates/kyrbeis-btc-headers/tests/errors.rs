//! Every HeaderError variant maps to fixed text with no URL or hex.

use kyrbeis_btc_headers::error::HeaderError::{self, *};
use kyrbeis_ledger::AppError;

const ALL: [(HeaderError, &str); 11] = [
    (BadLength, "header bad length"),
    (HashMismatch, "header hash mismatch"),
    (BadPow, "header proof of work"),
    (Disagreement, "header disagreement"),
    (SourceFailed, "header source failed"),
    (Status, "header source status"),
    (BadText, "header source bad text"),
    (BadHex, "header source bad hex"),
    (Timeout, "header source timeout"),
    (Oversize, "header source oversize"),
    (Transport, "header source transport"),
];

// proves HDR-6.1
#[test]
fn each_variant_has_its_fixed_text() {
    for (e, text) in ALL {
        match AppError::from(e) {
            AppError::Store(s) => assert_eq!(s, text),
            other => panic!("unexpected {other:?}"),
        }
    }
}

// proves HDR-6.2
#[test]
fn texts_hold_no_url_and_no_hex_run() {
    for (e, _) in ALL {
        let AppError::Store(s) = AppError::from(e) else {
            panic!()
        };
        assert!(!s.contains("://") && !s.contains("http"));
        let longest = s
            .split(|c: char| !c.is_ascii_hexdigit())
            .map(str::len)
            .max()
            .unwrap_or(0);
        assert!(longest < 16, "{s}");
    }
}
