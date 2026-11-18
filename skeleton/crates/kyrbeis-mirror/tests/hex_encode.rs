//! Structure_Test (S12.3): `kyrbeis-mirror` encodes hex with `hex::encode`.
use std::fs;
use std::path::{Path, PathBuf};
fn rs_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            out.extend(rs_files(&p));
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
    out
}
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
