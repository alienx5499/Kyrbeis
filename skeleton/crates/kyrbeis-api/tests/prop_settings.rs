// proves NFR-1.3, NFR-1.4: every property test runs at least 256 cases, names
// its requirement id and persists failures under tests/regressions/.
use std::fs;
use std::path::{Path, PathBuf};

const MIN_CASES: u64 = 256;
// Built from parts so this file does not match its own scan.
fn marker() -> String {
    format!("{}{}", "proptest", "!")
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// True when a `// proves` comment carries an id such as API-3.1 or LOOP-1.1.
fn has_proves_id(src: &str) -> bool {
    src.lines().any(|l| {
        let Some(i) = l.find("// proves ") else {
            return false;
        };
        let rest = &l[i + "// proves ".len()..];
        let word: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '.')
            .collect();
        // `API-3.1` (dash form) or `S6.3` (letters directly followed by digits).
        let p: String = word
            .chars()
            .take_while(|c| c.is_ascii_uppercase())
            .collect();
        let n = word[p.len()..].trim_start_matches('-');
        !p.is_empty() && n.chars().next().is_some_and(|c| c.is_ascii_digit())
    })
}

fn case_counts(src: &str) -> Vec<u64> {
    src.match_indices("cases:")
        .map(|(i, _)| {
            let digits: String = src[i + 6..]
                .trim_start()
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '_')
                .filter(|c| *c != '_')
                .collect();
            digits.parse().unwrap_or(0)
        })
        .collect()
}

fn persists_to_regressions(src: &str) -> bool {
    src.contains("failure_persistence: Some(") && src.contains("\"tests/regressions/")
}

/// Problems found in one source text; empty when it conforms.
fn check(src: &str) -> Vec<String> {
    let blocks = src.matches(marker().as_str()).count();
    if blocks == 0 {
        return vec![];
    }
    let mut bad = vec![];
    let cases = case_counts(src);
    if cases.len() < blocks {
        bad.push("a property block has no `cases:`".to_string());
    }
    if cases.iter().any(|c| *c < MIN_CASES) {
        bad.push(format!("cases below {MIN_CASES}"));
    }
    if !has_proves_id(src) {
        bad.push("no `// proves <ID>` comment".to_string());
    }
    if !persists_to_regressions(src) {
        bad.push("no failure persistence under tests/regressions/".to_string());
    }
    bad
}

fn good_sample() -> String {
    format!(
        "// proves API-3.1\n{}{{\n#![proptest_config(ProptestConfig {{\ncases: 256,\n\
         failure_persistence: Some(Box::new(FileFailurePersistence::Direct(\n\
         \"tests/regressions/x.txt\"))),\n..ProptestConfig::default()\n}})]\n}}\n",
        marker() + " "
    )
}

#[test]
fn scanner_accepts_a_conforming_sample() {
    assert_eq!(check(&good_sample()), Vec::<String>::new());
}

#[test]
fn scanner_flags_each_missing_element() {
    let good = good_sample();
    let low = good.replace("cases: 256", "cases: 255");
    assert!(check(&low).iter().any(|m| m.contains("below")));
    let none = good.replace("cases: 256,", "");
    assert!(check(&none).iter().any(|m| m.contains("no `cases:`")));
    let no_id = good.replace("// proves API-3.1", "// proves nothing");
    assert!(check(&no_id).iter().any(|m| m.contains("proves")));
    let no_comment = good.replace("// proves API-3.1", "");
    assert!(check(&no_comment).iter().any(|m| m.contains("proves")));
    let elsewhere = good.replace("tests/regressions/", "target/");
    assert!(check(&elsewhere).iter().any(|m| m.contains("persistence")));
    let none_set = good.replace("failure_persistence: Some(", "x: Some(");
    assert!(check(&none_set).iter().any(|m| m.contains("persistence")));
}

#[test]
fn proves_ids_accept_real_forms() {
    assert!(has_proves_id("    // proves LOOP-1.1, LOOP-2.1"));
    assert!(has_proves_id("// proves API-3.1 to API-3.6: text"));
    assert!(!has_proves_id("// proves 3.1"));
    assert!(!has_proves_id("// proves api-3.1"));
}

#[test]
fn every_property_test_conforms() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = vec![];
    for krate in ["kyrbeis-api", "kyrbeis-mcp"] {
        for sub in ["tests", "src"] {
            rs_files(&root.join(krate).join(sub), &mut files);
        }
    }
    let mut failures = vec![];
    let mut scanned = 0;
    for f in files {
        if f.file_name().is_some_and(|n| n == "prop_settings.rs") {
            continue;
        }
        let src = fs::read_to_string(&f).unwrap();
        if src.contains(marker().as_str()) {
            scanned += 1;
        }
        for m in check(&src) {
            failures.push(format!("{}: {m}", f.display()));
        }
    }
    assert!(
        scanned >= 7,
        "expected the props_*.rs files, scanned {scanned}"
    );
    assert!(failures.is_empty(), "{failures:#?}");
}
