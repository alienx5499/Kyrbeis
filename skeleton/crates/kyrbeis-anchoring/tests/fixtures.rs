//! The OTS fixtures that other tests read must exist (H8.2): a missing file fails, never skips.
use std::path::Path;

#[test]
fn fixtures_must_exist() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../kyrbeis-ots/tests/fixtures");
    for name in ["pending.ots", "confirmed.ots"] {
        let path = Path::new(dir).join(name);
        assert!(path.exists(), "missing fixture: {}", path.display());
    }
}
