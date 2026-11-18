//! Path redaction: keep repo-relative paths in clear, name every other case.
//! Requirements W4.1, W4.2, W4.4, W4.6, H12.1.

use std::path::{Component, Path, PathBuf};

use crate::domain::PathField;

/// Returns `Repo(relative)` for a path inside `repo_root` (after resolving
/// symlinks). A secret file name gives `Redacted`; a path outside the repo,
/// lexically or through a symlink, gives `OutsideRepo`. Neither carries any
/// part of `raw`.
pub fn redact_path(raw: &str, repo_root: &Path) -> PathField {
    if raw.is_empty() || raw.contains('\\') || raw.chars().any(char::is_control) {
        return PathField::Redacted;
    }
    if Path::new(raw)
        .file_name()
        .is_some_and(|n| is_secret_name(&n.to_string_lossy()))
    {
        return PathField::Redacted;
    }
    let Ok(canon_root) = repo_root.canonicalize() else {
        return PathField::Redacted;
    };
    let parts = match relative_parts(raw, repo_root, &canon_root) {
        Parts::Inside(parts) => parts,
        Parts::Outside => return PathField::OutsideRepo,
        Parts::Invalid => return PathField::Redacted,
    };
    let mut full = canon_root.clone();
    full.extend(&parts);
    let Some(resolved) = resolve_existing(&full) else {
        return PathField::Redacted;
    };
    if !resolved.starts_with(&canon_root) {
        return PathField::OutsideRepo;
    }
    if resolved
        .file_name()
        .is_some_and(|n| is_secret_name(&n.to_string_lossy()))
    {
        return PathField::Redacted;
    }
    PathField::Repo(parts.join("/"))
}

enum Parts {
    Inside(Vec<String>),
    Outside,
    Invalid,
}

/// Lexical components below the repo root; `Outside` for traversal or a path
/// under another root.
fn relative_parts(raw: &str, repo_root: &Path, canon_root: &Path) -> Parts {
    let path = Path::new(raw);
    let rel: PathBuf = if path.is_absolute() {
        match path
            .strip_prefix(canon_root)
            .or_else(|_| path.strip_prefix(repo_root))
        {
            Ok(rel) => rel.to_path_buf(),
            Err(_) => return Parts::Outside,
        }
    } else {
        path.to_path_buf()
    };
    let mut parts = Vec::new();
    for comp in rel.components() {
        match comp {
            Component::Normal(s) => match s.to_str() {
                Some(text) => parts.push(text.to_string()),
                None => return Parts::Invalid,
            },
            Component::CurDir => {}
            _ => return Parts::Outside,
        }
    }
    if parts.is_empty() {
        Parts::Invalid
    } else {
        Parts::Inside(parts)
    }
}

/// Real path of `full`, or of its nearest existing ancestor plus the rest.
fn resolve_existing(full: &Path) -> Option<PathBuf> {
    let mut existing = full.to_path_buf();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    loop {
        if let Ok(real) = existing.canonicalize() {
            let mut out = real;
            out.extend(tail.iter().rev());
            return Some(out);
        }
        // A dangling symlink must not be treated as a plain missing name.
        if existing.symlink_metadata().is_ok() {
            return None;
        }
        tail.push(existing.file_name()?.to_os_string());
        if !existing.pop() {
            return None;
        }
    }
}

fn is_secret_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    (lower.starts_with(".env") && lower != ".env.example")
        || lower.ends_with(".pem")
        || lower.ends_with(".key")
}
