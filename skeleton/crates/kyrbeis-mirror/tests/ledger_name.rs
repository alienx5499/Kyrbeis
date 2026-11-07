use kyrbeis_ledger::domain::journal::LedgerId;
use kyrbeis_mirror::error::MirrorError;
use kyrbeis_mirror::ledger_name::{check, check_file_ledger};

fn id(s: &str) -> LedgerId {
    LedgerId::new(s.to_string())
}

#[test]
fn accepts_plain_names() {
    assert_eq!(check(&id("agent-actions")), Ok("agent-actions"));
    assert_eq!(check(&id("a")), Ok("a"));
    assert_eq!(check(&id("..a")), Ok("..a"));
    assert_eq!(check(&id("a.jsonl")), Ok("a.jsonl"));
}

#[test]
fn rejects_separators() {
    for s in ["a/b", "/a", "a/", "a\\b", "\\"] {
        assert_eq!(check(&id(s)), Err(MirrorError::BadLedgerName), "{s:?}");
    }
}

#[test]
fn rejects_dot_names() {
    for s in [".", ".."] {
        assert_eq!(check(&id(s)), Err(MirrorError::BadLedgerName), "{s:?}");
    }
}

#[test]
fn rejects_nul_and_control_characters() {
    for s in ["a\0b", "\0", "a\nb", "a\tb", "a\u{7f}b", "a\u{1f}"] {
        assert_eq!(check(&id(s)), Err(MirrorError::BadLedgerName), "{s:?}");
    }
}

#[test]
fn length_bounds() {
    assert_eq!(check(&id("")), Err(MirrorError::BadLedgerName));
    let ok = "a".repeat(128);
    assert_eq!(check(&id(&ok)), Ok(ok.as_str()));
    assert_eq!(
        check(&id(&"a".repeat(129))),
        Err(MirrorError::BadLedgerName)
    );
    // 43 three-byte characters are 129 bytes: the limit is in bytes.
    assert_eq!(check(&id(&"€".repeat(43))), Err(MirrorError::BadLedgerName));
}

#[test]
fn file_ledger_rejects_jsonl_suffix() {
    assert_eq!(check_file_ledger(&id("a")), Ok("a"));
    assert_eq!(check_file_ledger(&id("a.jsonl.txt")), Ok("a.jsonl.txt"));
    assert_eq!(check_file_ledger(&id("jsonl")), Ok("jsonl"));
    for s in ["a.jsonl", ".jsonl"] {
        assert_eq!(
            check_file_ledger(&id(s)),
            Err(MirrorError::BadLedgerName),
            "{s:?}"
        );
    }
}

#[test]
fn file_ledger_still_applies_base_rules() {
    assert_eq!(
        check_file_ledger(&id("a/b")),
        Err(MirrorError::BadLedgerName)
    );
    assert_eq!(
        check_file_ledger(&id("..")),
        Err(MirrorError::BadLedgerName)
    );
}
