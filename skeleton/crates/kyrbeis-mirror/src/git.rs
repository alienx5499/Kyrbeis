//! GitHub contents API mirror (feature `http`, MIR-5). Adapter part.
//!
//! `publish` reads, decides, then writes: proof file first, line file second.
//! A refused decision makes no `PUT` (MIR-5.2, 5.6).
use std::time::Duration;

use kyrbeis_anchoring::app::mirror::{Mirror, MirrorEntry};
use kyrbeis_ledger::AppError;
use kyrbeis_ledger::domain::journal::LedgerId;

use crate::codec::{encode_line, parse_file};
use crate::decide::{Plan, decide};
use crate::error::MirrorError;
use crate::git_api::{Api, segment};
use crate::git_config::GitConfig;
use crate::ledger_name::check_file_ledger;

/// Mirror kept in a GitHub repository.
pub struct GitMirror {
    api: Api,
}

impl GitMirror {
    pub fn new(
        cfg: GitConfig,
        timeout: Duration,
        max_response: usize,
    ) -> Result<Self, MirrorError> {
        Ok(Self {
            api: Api::new(cfg, timeout, max_response)?,
        })
    }

    async fn with_proof(&self, name: &str, mut e: MirrorEntry) -> Result<MirrorEntry, MirrorError> {
        e.ots = self
            .api
            .get(&ots_path(name, e.tree_size))
            .await?
            .map(|r| r.bytes);
        Ok(e)
    }

    async fn write_proof(&self, name: &str, e: &MirrorEntry, msg: &str) -> Result<(), MirrorError> {
        let Some(ots) = &e.ots else { return Ok(()) };
        let path = ots_path(name, e.tree_size);
        let sha = self.api.get(&path).await?.map(|r| r.sha);
        self.api.put(&path, msg, ots, sha.as_deref()).await
    }
}

fn line_path(name: &str) -> String {
    format!("{}.jsonl", segment(name))
}

fn ots_path(name: &str, size: u64) -> String {
    format!("{}/{size}.ots", segment(name))
}

impl Mirror for GitMirror {
    async fn publish(&self, entry: &MirrorEntry) -> Result<(), AppError> {
        let name = check_file_ledger(&entry.ledger)?;
        let file = self.api.get(&line_path(name)).await?;
        let text = match &file {
            Some(r) => String::from_utf8(r.bytes.clone()).map_err(|_| MirrorError::BadLine)?,
            None => String::new(),
        };
        let parsed = parse_file(&text)?;
        let latest = match parsed.last() {
            Some(e) => Some(self.with_proof(name, e.clone()).await?),
            None => None,
        };
        let same = match parsed.iter().find(|e| e.tree_size == entry.tree_size) {
            Some(e) => Some(self.with_proof(name, e.clone()).await?),
            None => None,
        };
        let n = entry.tree_size;
        match decide(latest.as_ref(), same.as_ref(), entry)? {
            Plan::NoChange => {}
            Plan::AddProof => {
                self.write_proof(name, entry, &format!("mirror: proof {n}"))
                    .await?
            }
            Plan::Append => {
                let msg = format!("mirror: append {n}");
                self.write_proof(name, entry, &msg).await?;
                let mut out = text;
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push('\n');
                }
                out.push_str(&encode_line(entry));
                out.push('\n');
                let sha = file.as_ref().map(|r| r.sha.as_str());
                self.api
                    .put(&line_path(name), &msg, out.as_bytes(), sha)
                    .await?;
            }
        }
        Ok(())
    }

    async fn entries(&self, ledger: &LedgerId) -> Result<Vec<MirrorEntry>, AppError> {
        let name = check_file_ledger(ledger)?;
        let text = match self.api.get(&line_path(name)).await? {
            Some(r) => String::from_utf8(r.bytes).map_err(|_| MirrorError::BadLine)?,
            None => String::new(),
        };
        let mut out = Vec::new();
        for e in parse_file(&text)? {
            out.push(self.with_proof(name, e).await?);
        }
        Ok(out)
    }
}
