//! Source and manifest scans used by the layering tests, with `std::fs` only.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Every `.rs` file under `dir`, sorted. A missing `dir` gives an empty list.
pub fn rs_files(dir: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    let mut out: Vec<PathBuf> = entries
        .flat_map(|e| {
            let p = e.path();
            match (p.is_dir(), p.extension().is_some_and(|x| x == "rs")) {
                (true, _) => rs_files(&p),
                (false, true) => vec![p],
                _ => Vec::new(),
            }
        })
        .collect();
    out.sort();
    out
}

/// The file's text; panics with the path when it cannot be read.
pub fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

/// `path` relative to `base` for messages, or the full path when outside it.
pub fn rel(base: &Path, path: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .display()
        .to_string()
}

/// Source text with `//` comments and string-literal contents blanked out.
pub fn code_only(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let mut in_str = false;
        let mut prev = ' ';
        let mut kept = String::new();
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if !in_str && c == '/' && chars.get(i + 1) == Some(&'/') {
                break;
            }
            if c == '"' && prev != '\\' {
                in_str = !in_str;
                kept.push('"');
            } else if !in_str {
                kept.push(c);
            }
            prev = c;
            i += 1;
        }
        out.push_str(&kept);
        out.push('\n');
    }
    out
}

/// The path text of every `use` declaration (up to the closing `;`).
pub fn use_paths(code: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut current: Option<String> = None;
    for line in code.lines() {
        let trimmed = line.trim();
        if current.is_none() {
            let rest = trimmed
                .strip_prefix("pub(crate) use ")
                .or_else(|| trimmed.strip_prefix("pub use "))
                .or_else(|| trimmed.strip_prefix("use "));
            if let Some(rest) = rest {
                current = Some(rest.to_string());
            }
        } else if let Some(buf) = current.as_mut() {
            buf.push(' ');
            buf.push_str(trimmed);
        }
        if current.as_ref().is_some_and(|b| b.contains(';')) {
            let buf = current.take().unwrap_or_default();
            let end = buf.find(';').unwrap_or(buf.len());
            found.push(buf[..end].trim().to_string());
        }
    }
    found
}

/// True when `path` is `prefix` or a path below it.
pub fn starts_with_path(path: &str, prefix: &str) -> bool {
    path == prefix || path.starts_with(&format!("{prefix}::"))
}

/// Entries (key, full line) of one `[section]` of a Cargo.toml.
pub fn section_entries(manifest: &str, section: &str) -> Vec<(String, String)> {
    let header = format!("[{section}]");
    let mut inside = false;
    let mut out = Vec::new();
    for line in manifest.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            inside = t == header;
        } else if inside
            && !t.is_empty()
            && !t.starts_with('#')
            && let Some((k, _)) = t.split_once('=')
        {
            out.push((k.trim().to_string(), t.to_string()));
        }
    }
    out
}

/// This crate's name. A dev-dependency on it is test-only and names no
/// production code, so dependency scans leave it out.
pub const SELF_NAME: &str = "kyrbeis-test-support";

/// Sorted names of the `path =` dependencies in one `[section]`, without this crate.
pub fn path_deps(manifest: &str, section: &str) -> Vec<String> {
    let mut out: Vec<String> = section_entries(manifest, section)
        .into_iter()
        .filter(|(k, line)| line.contains("path =") && k != SELF_NAME)
        .map(|(k, _)| k)
        .collect();
    out.sort();
    out
}

/// `file: N lines` for every file longer than `max` lines, named relative to `base`.
pub fn over_lines(files: &[PathBuf], max: usize, base: &Path) -> Vec<String> {
    files
        .iter()
        .map(|f| (rel(base, f), read(f).lines().count()))
        .filter(|(_, n)| *n > max)
        .map(|(f, n)| format!("{f}: {n} lines"))
        .collect()
}

/// `(line number, needle)` for every banned needle in `code`. A needle with
/// `::` or a leading `.` is matched as text; a plain word as a whole token.
pub fn banned_hits<'a>(code: &str, banned: &[&'a str]) -> Vec<(usize, &'a str)> {
    let mut hits = Vec::new();
    for (n, line) in code.lines().enumerate() {
        let tokens: Vec<&str> = line
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .collect();
        for needle in banned {
            let hit = if needle.contains("::") || needle.starts_with('.') {
                line.contains(needle)
            } else {
                tokens.contains(needle)
            };
            if hit {
                hits.push((n + 1, *needle));
            }
        }
    }
    hits
}

/// Panics when `openssl` is in the tree of `krate` with its `http` feature on.
/// Skips with a notice when cargo cannot run or cannot resolve offline.
pub fn assert_no_openssl_with_http(krate: &str) {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let out = match Command::new(cargo)
        .args(["tree", "--offline", "-i", "openssl", "-p", krate])
        .args(["--features", "http"])
        .output()
    {
        Ok(out) => out,
        Err(e) => {
            eprintln!("skipped: cargo cannot run: {e}");
            return;
        }
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    if out.status.success() {
        assert!(
            stdout.trim().is_empty(),
            "openssl is in the tree:\n{stdout}"
        );
    } else if stderr.contains("did not match any packages") {
        // openssl is not in the lockfile at all: the strongest answer.
    } else if stderr.contains("offline") || stderr.contains("failed to download") {
        eprintln!("skipped: cargo cannot resolve offline: {stderr}");
    } else {
        panic!("cargo tree failed unexpectedly: {stderr}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_only_drops_comments_and_string_contents() {
        let got = code_only("let a = \"x // y\"; // note\nuse std::fs;");
        assert_eq!(got, "let a = \"\"; \nuse std::fs;\n");
    }

    #[test]
    fn use_paths_joins_multi_line_uses() {
        let code = "use a::{\n    b,\n    c,\n};\npub use d::e;\nlet x = 1;";
        assert_eq!(use_paths(code), vec!["a::{ b, c, }", "d::e"]);
    }

    #[test]
    fn banned_hits_matches_paths_as_text_and_words_as_tokens() {
        let code = "let x = tokio_util::a;\nstd::fs::read(p).await;\nlet asyncish = 1;";
        let banned = ["tokio", "std::fs", ".await", "async"];
        assert_eq!(
            banned_hits(code, &banned),
            vec![(2, "std::fs"), (2, ".await")]
        );
    }

    #[test]
    fn starts_with_path_needs_a_segment_boundary() {
        assert!(starts_with_path("crate::app", "crate::app"));
        assert!(starts_with_path("crate::app::x", "crate::app"));
        assert!(!starts_with_path("crate::apple", "crate::app"));
    }

    #[test]
    fn path_deps_skips_registry_deps_comments_and_this_crate() {
        let manifest = "[dependencies]\n# kyrbeis-x = { path = \"x\" }\nb = { path = \"../b\" }\n\
            a = { path = \"../a\" }\nserde = \"1\"\n[dev-dependencies]\n\
            kyrbeis-test-support = { path = \"../t\" }\nc = { path = \"../c\" }\n";
        assert_eq!(path_deps(manifest, "dependencies"), vec!["a", "b"]);
        assert_eq!(path_deps(manifest, "dev-dependencies"), vec!["c"]);
    }
}
