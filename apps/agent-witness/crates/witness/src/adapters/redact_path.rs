//! Path redaction: keep repo-relative paths in clear, redact everything else.
//! Requirements W4.1, W4.2, W4.4, W4.6.

use std::path::{Component, Path, PathBuf};

use crate::domain::PathField;

/// Returns `Repo(relative)` only when `raw` names a path inside `repo_root`
/// (after resolving symlinks) that is not a secret file name; otherwise
/// `Redacted`, which carries no part of `raw`.
pub fn redact_path(raw: &str, repo_root: &Path) -> PathField {
    match relative_in_repo(raw, repo_root) {
        Some(rel) => PathField::Repo(rel),
        None => PathField::Redacted,
    }
}

fn relative_in_repo(raw: &str, repo_root: &Path) -> Option<String> {
    if raw.is_empty() || raw.contains('\\') || raw.chars().any(char::is_control) {
        return None;
    }
    let canon_root = repo_root.canonicalize().ok()?;
    let parts = relative_parts(raw, repo_root, &canon_root)?;
    let name = parts.last()?;
    if is_secret_name(name) {
        return None;
    }
    let mut full = canon_root.clone();
    full.extend(&parts);
    let resolved = resolve_existing(&full)?;
    if !resolved.starts_with(&canon_root) {
        return None;
    }
    if resolved
        .file_name()
        .is_some_and(|n| is_secret_name(&n.to_string_lossy()))
    {
        return None;
    }
    Some(parts.join("/"))
}

/// Lexical components below the repo root; `None` for traversal or no components.
fn relative_parts(raw: &str, repo_root: &Path, canon_root: &Path) -> Option<Vec<String>> {
    let path = Path::new(raw);
    let rel: PathBuf = if path.is_absolute() {
        path.strip_prefix(canon_root)
            .or_else(|_| path.strip_prefix(repo_root))
            .ok()?
            .to_path_buf()
    } else {
        path.to_path_buf()
    };
    let mut parts = Vec::new();
    for comp in rel.components() {
        match comp {
            Component::Normal(s) => parts.push(s.to_str()?.to_string()),
            Component::CurDir => {}
            _ => return None,
        }
    }
    if parts.is_empty() { None } else { Some(parts) }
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
    lower.starts_with(".env") || lower.ends_with(".pem") || lower.ends_with(".key")
}
