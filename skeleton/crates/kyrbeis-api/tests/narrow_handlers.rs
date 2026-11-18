// proves S2.4: a handler in routes/ takes only the narrow trait it uses. It
// never reaches the whole `Backend` through the state's `backend` field.
use std::fs;
use std::path::PathBuf;

fn routes() -> Vec<(String, String)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/routes");
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let code = fs::read_to_string(&path)
            .unwrap()
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        out.push((name, code));
    }
    out.sort();
    out
}

#[test]
fn handlers_take_narrow_traits() {
    let files = routes();
    assert!(files.len() >= 10);
    for (name, code) in &files {
        assert!(
            !code.contains(".backend"),
            "routes/{name} uses the whole Backend"
        );
        assert!(
            !code.contains("dyn Backend"),
            "routes/{name} names dyn Backend"
        );
    }
    for read_file in ["documents.rs", "head.rs", "proofs.rs"] {
        let (_, code) = files.iter().find(|(n, _)| n == read_file).unwrap();
        assert!(
            code.contains("LedgerReads") || code.contains(".reads()"),
            "routes/{read_file} does not use LedgerReads"
        );
    }
}
