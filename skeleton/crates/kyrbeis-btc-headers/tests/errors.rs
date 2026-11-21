//! Every HeaderError variant maps to fixed text with no URL or hex.

use kyrbeis_btc_headers::error::HeaderError::{self, *};
use kyrbeis_ledger::AppError;

const ALL: [(HeaderError, &str); 11] = [
    (BadLength, "header bad length"),
    (HashMismatch, "header hash mismatch"),
    (BadPow, "header proof of work"),
    (Disagreement, "header disagreement"),
    (SourceFailed, "header source failed"),
    (Status(429), "header source status"),
    (BadText, "header source bad text"),
    (BadHex, "header source bad hex"),
    (Timeout, "header source timeout"),
    (Oversize, "header source oversize"),
    (Transport, "header source transport"),
];

// proves HDR-6.1, T7.1
#[test]
fn only_disagreement_maps_to_its_own_variant() {
    for (e, _) in ALL {
        let want = if e == Disagreement {
            AppError::HeaderDisagreement
        } else {
            AppError::HeaderUnavailable
        };
        assert_eq!(AppError::from(e), want, "{e:?}");
    }
}

// proves HDR-6.2
#[test]
fn texts_hold_no_url_and_no_hex_run() {
    for (e, text) in ALL {
        assert_eq!(e.text(), text);
        for s in [text.to_string(), AppError::from(e).to_string()] {
            assert!(!s.contains("://") && !s.contains("http"));
            let longest = s
                .split(|c: char| !c.is_ascii_hexdigit())
                .map(str::len)
                .max()
                .unwrap_or(0);
            assert!(longest < 16, "{s}");
        }
    }
}

#[test]
fn status_display_adds_only_the_code() {
    assert_eq!(Status(429).to_string(), "header source status 429");
    assert_eq!(Timeout.to_string(), "header source timeout");
}
