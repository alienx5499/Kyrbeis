//! Atomic file write: temp file in the same directory, fsync, rename, fsync directory.

use crate::error::MirrorError;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

/// Whether a write waits for the disk. The temp-file-then-rename step, which keeps
/// readers from seeing a half-written file, happens either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Durability {
    /// Flush the file and its directory, so the write survives a crash or power loss.
    Synced,
    /// Skip both flushes. Only for tests, where a flush costs time and proves nothing.
    Unsynced,
}

/// Writes `bytes` to `path` so a reader sees the old or the new content, never a mix.
/// A leftover `.{file}.tmp` from an earlier crash is overwritten.
pub fn write(path: &Path, bytes: &[u8], durability: Durability) -> Result<(), MirrorError> {
    let io = |_: std::io::Error| MirrorError::Io;
    let name = path.file_name().ok_or(MirrorError::Io)?;
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    fs::create_dir_all(parent).map_err(io)?;

    let mut tmp_name = std::ffi::OsString::from(".");
    tmp_name.push(name);
    tmp_name.push(".tmp");
    let tmp = parent.join(tmp_name);

    let result = (|| {
        let mut f = File::create(&tmp)?;
        f.write_all(bytes)?;
        if durability == Durability::Synced {
            f.sync_all()?;
        }
        drop(f);
        fs::rename(&tmp, path)
    })();
    if let Err(e) = result {
        let _ = fs::remove_file(&tmp);
        return Err(io(e));
    }

    // Directory sync is best effort: opening a directory fails on some platforms.
    if durability == Durability::Synced
        && let Ok(dir) = File::open(parent)
    {
        let _ = dir.sync_all();
    }
    Ok(())
}
