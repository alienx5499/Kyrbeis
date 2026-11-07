//! Atomic write: exact bytes, replace, no temp left, stale temp tolerated. // proves MIR-4.3

use kyrbeis_mirror::fs_atomic::write;

fn names(dir: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

#[test]
fn writes_exact_bytes_and_leaves_no_tmp() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("a.jsonl");
    write(&p, b"hello\n").unwrap();
    assert_eq!(std::fs::read(&p).unwrap(), b"hello\n");
    assert_eq!(names(d.path()), vec!["a.jsonl".to_string()]);
}

#[test]
fn overwrite_replaces_content() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("a.jsonl");
    write(&p, b"first and longer").unwrap();
    write(&p, b"second").unwrap();
    assert_eq!(std::fs::read(&p).unwrap(), b"second");
    assert_eq!(names(d.path()), vec!["a.jsonl".to_string()]);
}

#[test]
fn stale_tmp_does_not_block_and_is_gone() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("a.jsonl");
    std::fs::write(d.path().join(".a.jsonl.tmp"), b"stale junk").unwrap();
    write(&p, b"fresh").unwrap();
    assert_eq!(std::fs::read(&p).unwrap(), b"fresh");
    assert_eq!(names(d.path()), vec!["a.jsonl".to_string()]);
}

#[test]
fn creates_nested_parent_dirs() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("x").join("y").join("a.jsonl");
    write(&p, b"deep").unwrap();
    assert_eq!(std::fs::read(&p).unwrap(), b"deep");
}
