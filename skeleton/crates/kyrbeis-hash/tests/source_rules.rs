//! Source rules for core code: no unwrap, unsafe, floats, IO or async.
//! proves HSH-10, MRK-6 (H17.2)

use std::fs;
use std::path::{Path, PathBuf};

/// Text patterns that must not appear in non-test core code, with a class name.
const FORBIDDEN: &[(&str, &str)] = &[
    (".unwrap()", "unwrap"),
    (".expect(", "expect"),
    ("std::fs", "io"),
    ("std::net", "io"),
    ("std::io::", "io"),
    ("std::process", "io"),
    ("println!", "io"),
    ("eprintln!", "io"),
    (".await", "async"),
];

/// Identifiers that must not appear as whole words.
const FORBIDDEN_WORDS: &[(&str, &str)] = &[
    ("unsafe", "unsafe"),
    ("f32", "float"),
    ("f64", "float"),
    ("tokio", "io"),
    ("async", "async"),
];

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Drops everything from `//` to the end of the line, and any `#[cfg(test)]`
/// module that runs to the end of the file.
fn code_of(source: &str) -> String {
    let mut out = String::new();
    for line in source.lines() {
        if line.trim() == "#[cfg(test)]" {
            break;
        }
        let code = line.split("//").next().unwrap_or("");
        out.push_str(code);
        out.push('\n');
    }
    out
}

fn has_word(code: &str, word: &str) -> bool {
    code.match_indices(word).any(|(i, _)| {
        let before = code[..i].chars().next_back();
        let after = code[i + word.len()..].chars().next();
        !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
    })
}

/// A decimal literal such as `1.5`: digits, a dot, then a digit.
fn has_float_literal(code: &str) -> bool {
    let chars: Vec<char> = code.chars().collect();
    (0..chars.len()).any(|i| {
        chars[i] == '.'
            && i > 0
            && chars[i - 1].is_ascii_digit()
            && chars.get(i + 1).is_some_and(char::is_ascii_digit)
            && {
                let mut start = i - 1;
                while start > 0 && chars[start - 1].is_ascii_digit() {
                    start -= 1;
                }
                start == 0 || !(is_ident(chars[start - 1]) || chars[start - 1] == '.')
            }
    })
}

/// Returns the class names of every rule that the source breaks.
fn violations(source: &str) -> Vec<&'static str> {
    let code = code_of(source);
    let mut found: Vec<&'static str> = Vec::new();
    for (pattern, class) in FORBIDDEN {
        if code.contains(pattern) {
            found.push(class);
        }
    }
    for (word, class) in FORBIDDEN_WORDS {
        if has_word(&code, word) {
            found.push(class);
        }
    }
    if has_float_literal(&code) {
        found.push("float literal");
    }
    found.sort_unstable();
    found.dedup();
    found
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("source dir is readable") {
        let path = entry.expect("dir entry is readable").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn hash_and_merkle_sources_have_no_unwrap_unsafe_float_or_io() {
    let hash_src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let merkle = Path::new(env!("CARGO_MANIFEST_DIR")).join("../kyrbeis-ledger/src/domain/merkle");
    let mut files = Vec::new();
    rust_files(&hash_src, &mut files);
    rust_files(&merkle, &mut files);
    assert!(
        files.len() >= 6,
        "expected hash and merkle sources, found {files:?}"
    );
    let mut failures = Vec::new();
    for file in &files {
        let source = fs::read_to_string(file).expect("source file is readable");
        let found = violations(&source);
        if !found.is_empty() {
            failures.push(format!("{}: {found:?}", file.display()));
        }
    }
    assert!(
        failures.is_empty(),
        "core source rules broken:\n{}",
        failures.join("\n")
    );
}

#[test]
fn source_scan_flags_each_class_on_in_memory_text() {
    let cases: &[(&str, &str)] = &[
        ("let x = a.unwrap();", "unwrap"),
        ("let x = a.expect(\"m\");", "expect"),
        ("unsafe { f() }", "unsafe"),
        ("let x: f32 = y;", "float"),
        ("let x: f64 = y;", "float"),
        ("let x = 1.5;", "float literal"),
        ("use std::fs;", "io"),
        ("use std::net::TcpStream;", "io"),
        ("use std::io::Read;", "io"),
        ("use std::process::Command;", "io"),
        ("println!(\"x\");", "io"),
        ("eprintln!(\"x\");", "io"),
        ("use tokio::time;", "io"),
        ("async fn run() {}", "async"),
        ("let v = f().await;", "async"),
    ];
    for (text, class) in cases {
        assert!(
            violations(text).contains(class),
            "{text:?} not flagged as {class}"
        );
    }
}

#[test]
fn source_scan_accepts_clean_code_and_comments() {
    let clean = "let a = b.unwrap_or(0); // x.unwrap() in a comment\nlet t = pair.0.1;\nfor i in 0..3 {}\nn.is_f64();\n";
    assert!(violations(clean).is_empty(), "{:?}", violations(clean));
    assert!(violations("fn a() {}\n#[cfg(test)]\nmod t { fn b() { x.unwrap(); } }").is_empty());
}
