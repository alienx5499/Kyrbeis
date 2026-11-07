use kyrbeis_ledger::AppError;
use kyrbeis_mirror::error::MirrorError;

fn text(e: MirrorError) -> String {
    match AppError::from(e) {
        AppError::Store(s) => s,
        other => panic!("expected Store, got {other:?}"),
    }
}

#[test]
fn every_variant_has_fixed_text() {
    let cases = [
        (MirrorError::NotAppend, "mirror entry is not an append"),
        (
            MirrorError::Conflicting,
            "mirror entry conflicts with existing entry",
        ),
        (MirrorError::BadLedgerName, "mirror ledger name not allowed"),
        (MirrorError::BadLine, "mirror line malformed"),
        (MirrorError::BadHash, "mirror hash malformed"),
        (MirrorError::Io, "mirror io failed"),
        (MirrorError::Http, "mirror http failed"),
        (MirrorError::Oversize, "mirror response too large"),
        (MirrorError::Timeout, "mirror request timed out"),
    ];
    for (e, want) in cases {
        assert_eq!(text(e), want);
    }
}

#[test]
fn config_text_names_the_variable_only() {
    assert_eq!(
        text(MirrorError::Config("KYRBEIS_MIRROR_TOKEN")),
        "missing KYRBEIS_MIRROR_TOKEN"
    );
    assert_eq!(
        text(MirrorError::Config("KYRBEIS_MIRROR_REPO")),
        "missing KYRBEIS_MIRROR_REPO"
    );
}
