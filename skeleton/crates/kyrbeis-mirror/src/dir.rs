//! Directory mirror (MIR-4). Line file `{dir}/{ledger}.jsonl`, proof file
//! `{dir}/{ledger}/{tree_size}.ots`. An append writes the proof first, so a crash
//! leaves an orphan proof, never a line without its proof.
//!
//! The methods are `async` but use `std::fs` and never `.await`.

use crate::codec::{encode_line, parse_file};
use crate::decide::{Plan, decide};
use crate::error::MirrorError;
use crate::fs_atomic::{self, Durability};
use crate::ledger_name::check_file_ledger;
use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::LedgerId;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::Mutex;

/// Mirror that keeps its files in one directory.
#[derive(Debug)]
pub struct DirMirror {
    dir: PathBuf,
    write: Mutex<()>,
    durability: Durability,
}

impl DirMirror {
    /// A mirror whose writes survive a crash: every file and its directory are flushed.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self::with_durability(dir, Durability::Synced)
    }

    /// For tests only: the same files and atomic renames, without waiting for the disk.
    pub fn unsynced(dir: impl Into<PathBuf>) -> Self {
        Self::with_durability(dir, Durability::Unsynced)
    }

    fn with_durability(dir: impl Into<PathBuf>, durability: Durability) -> Self {
        Self {
            dir: dir.into(),
            write: Mutex::new(()),
            durability,
        }
    }

    pub fn durability(&self) -> Durability {
        self.durability
    }

    fn line_path(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{name}.jsonl"))
    }

    fn ots_path(&self, name: &str, size: u64) -> PathBuf {
        self.dir.join(name).join(format!("{size}.ots"))
    }

    /// Missing file reads as `None`; any other failure is `Io`.
    fn read_optional(path: &PathBuf) -> Result<Option<Vec<u8>>, MirrorError> {
        match std::fs::read(path) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(MirrorError::Io),
        }
    }

    fn read_text(&self, name: &str) -> Result<String, MirrorError> {
        match Self::read_optional(&self.line_path(name))? {
            None => Ok(String::new()),
            Some(b) => String::from_utf8(b).map_err(|_| MirrorError::BadLine),
        }
    }

    fn with_proof(&self, name: &str, mut e: MirrorEntry) -> Result<MirrorEntry, MirrorError> {
        e.ots = Self::read_optional(&self.ots_path(name, e.tree_size))?;
        Ok(e)
    }
}

impl Mirror for DirMirror {
    async fn publish(&self, entry: &MirrorEntry) -> Result<(), AppError> {
        let name = check_file_ledger(&entry.ledger)?;
        let _guard = self.write.lock().map_err(|_| MirrorError::Io)?;
        let text = self.read_text(name)?;
        let parsed = parse_file(&text)?;
        let latest = match parsed.last() {
            Some(e) => Some(self.with_proof(name, e.clone())?),
            None => None,
        };
        let same = match parsed.iter().find(|e| e.tree_size == entry.tree_size) {
            Some(e) => Some(self.with_proof(name, e.clone())?),
            None => None,
        };
        let plan = decide(latest.as_ref(), same.as_ref(), entry)?;
        match plan {
            Plan::NoChange => {}
            Plan::AddProof => {
                if let Some(ots) = &entry.ots {
                    fs_atomic::write(&self.ots_path(name, entry.tree_size), ots, self.durability)?;
                }
            }
            Plan::Append => {
                if let Some(ots) = &entry.ots {
                    fs_atomic::write(&self.ots_path(name, entry.tree_size), ots, self.durability)?;
                }
                let mut out = text;
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                out.push_str(&encode_line(entry));
                out.push('\n');
                fs_atomic::write(&self.line_path(name), out.as_bytes(), self.durability)?;
            }
        }
        Ok(())
    }

    async fn entries(&self, ledger: &LedgerId) -> Result<Vec<MirrorEntry>, AppError> {
        let name = check_file_ledger(ledger)?;
        let text = self.read_text(name)?;
        let mut out = Vec::new();
        for e in parse_file(&text)? {
            out.push(self.with_proof(name, e)?);
        }
        Ok(out)
    }
}
