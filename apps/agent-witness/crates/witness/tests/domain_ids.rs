//! Identities of Lines, actions and sessions (requirement W5.2, design "Document ids").

use witness::domain::ids::{INDEX_UUID, action_uuid, line_id, session_uuid};

const ABC_SHA256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// True when `s` is a lowercase hyphenated UUID text (8-4-4-4-12 lowercase hex).
fn is_lower_hyphenated_uuid(s: &str) -> bool {
    let parts: Vec<&str> = s.split('-').collect();
    let lens = [8, 4, 4, 4, 12];
    s.len() == 36
        && parts.len() == 5
        && parts.iter().zip(lens).all(|(p, n)| {
            p.len() == n
                && p.chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
        })
}

// proves W5.2
#[test]
fn line_id_is_sha256_of_line_bytes() {
    // Known SHA-256 vectors: the id is the lowercase hex digest of the exact bytes.
    assert_eq!(line_id(b"abc"), ABC_SHA256);
    assert_eq!(line_id(b""), EMPTY_SHA256);

    let id = line_id(b"abc");
    assert_eq!(id.len(), 64);
    assert!(
        id.chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    );

    // The id covers the exact bytes: a trailing newline changes it.
    assert_ne!(line_id(b"abc\n"), ABC_SHA256);
}

// proves W5.2
#[test]
fn uuid_derivation_is_valid_hyphenated_lowercase() {
    // Action UUID: first 16 bytes of SHA-256(line bytes), hyphenated.
    // ba7816bf 8f01 cfea 4141 40de5dae2223 are the first 16 bytes of SHA-256("abc").
    let action = action_uuid(b"abc");
    assert_eq!(action, "ba7816bf-8f01-cfea-4141-40de5dae2223");
    assert!(is_lower_hyphenated_uuid(&action));
    assert_eq!(action_uuid(b""), "e3b0c442-98fc-1c14-9afb-f4c8996fb924");

    // Session UUID: first 16 bytes of SHA-256("session\n" + first line id).
    // Vector: SHA-256("session\n" + ABC_SHA256) = fc45978b0440136a...
    let session = session_uuid(ABC_SHA256);
    assert_eq!(session, "fc45978b-0440-136a-cb68-97573a6dd6f1");
    assert!(is_lower_hyphenated_uuid(&session));

    // Deterministic, so a retried replay gets the same session id.
    assert_eq!(session_uuid(ABC_SHA256), session);
    // Different first Line gives a different session, and it differs from the action UUID.
    assert_ne!(session_uuid(EMPTY_SHA256), session);
    assert_ne!(session, action);

    // Index document constant.
    assert_eq!(INDEX_UUID, "00000000-0000-0000-0000-000000000001");
    assert!(is_lower_hyphenated_uuid(INDEX_UUID));
}
