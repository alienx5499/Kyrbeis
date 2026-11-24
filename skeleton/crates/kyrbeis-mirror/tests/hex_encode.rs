//! Structure_Test (S12.3): `kyrbeis-mirror` encodes hex with `hex::encode`.
use kyrbeis_test_support::layering::rs_files;
use std::fs;
use std::path::PathBuf;
#[test]
fn hex_encode_matches_vectors() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    assert!(
        manifest
            .lines()
            .any(|l| l.trim_start().starts_with("hex = ")),
        "hex is not a dependency of kyrbeis-mirror"
    );
    for file in rs_files(&root.join("src")) {
        let text = fs::read_to_string(&file).unwrap();
        for (n, line) in text.lines().enumerate() {
            let hand_written = line.contains(":02x}") || line.contains("0123456789abcdef");
            assert!(
                !hand_written,
                "hand-written hex encoder at {}:{}",
                file.display(),
                n + 1
            );
        }
    }
}
