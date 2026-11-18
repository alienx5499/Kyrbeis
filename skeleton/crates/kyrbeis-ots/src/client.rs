//! HTTPS calendar client (feature `http`, ANC-10).
use std::time::Duration;

use reqwest::{Client, Response, StatusCode};

use crate::calendar::Calendar;
use crate::error::OtsError;
use crate::parse::parse;
use crate::proof::{Attestation, MAGIC, Node, Proof, Receipt, TAG_SHA256, VERSION};
use crate::serialize::serialize;
use crate::verify::verify;

/// Calendars used by default.
pub const DEFAULT_CALENDARS: [&str; 2] = [
    "https://a.pool.opentimestamps.org",
    "https://b.pool.opentimestamps.org",
];
/// Calendars the public pools hand commitments to; a Pending attestation may name any of these.
pub const KNOWN_CALENDARS: [&str; 4] = [
    "https://alice.btc.calendar.opentimestamps.org",
    "https://bob.btc.calendar.opentimestamps.org",
    "https://finney.calendar.eternitywall.com",
    "https://btc.calendar.catallaxy.com",
];
const ACCEPT: &str = "application/vnd.opentimestamps.v1";

/// Calendar access over HTTP with a request timeout and a response size limit.
#[derive(Debug, Clone)]
pub struct CalendarClient {
    http: Client,
    bases: Vec<String>,
    max_response: usize,
}

impl CalendarClient {
    /// Use the given calendar base URLs.
    pub fn new(
        bases: Vec<String>,
        timeout: Duration,
        max_response: usize,
    ) -> Result<Self, OtsError> {
        let http = Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|_| OtsError::Calendar)?;
        let bases = bases
            .into_iter()
            .map(|b| b.trim_end_matches('/').to_owned())
            .collect();
        Ok(Self {
            http,
            bases,
            max_response,
        })
    }

    /// Use the two public pool calendars over HTTPS.
    pub fn with_defaults(timeout: Duration, max_response: usize) -> Result<Self, OtsError> {
        Self::new(
            DEFAULT_CALENDARS.map(String::from).to_vec(),
            timeout,
            max_response,
        )
    }

    async fn submit_one(&self, base: &str, root: &[u8; 32]) -> Result<Receipt, OtsError> {
        let resp = self
            .http
            .post(format!("{base}/digest"))
            .header("Accept", ACCEPT)
            .body(root.to_vec())
            .send()
            .await
            .map_err(map_err)?;
        if !resp.status().is_success() {
            return Err(OtsError::Calendar);
        }
        let bytes = self.read_bounded(resp).await?;
        // Keep the bytes verbatim, but refuse an answer that is not a fragment.
        parse_fragment(root, &bytes)?;
        Ok(Receipt {
            calendar: base.to_owned(),
            bytes,
        })
    }

    /// A calendar this client may ask: one of its configured bases or a known public calendar.
    fn knows(&self, url: &str) -> bool {
        let url = url.trim_end_matches('/');
        self.bases.iter().any(|b| b.trim_end_matches('/') == url) || KNOWN_CALENDARS.contains(&url)
    }

    async fn read_bounded(&self, mut resp: Response) -> Result<Vec<u8>, OtsError> {
        if resp
            .content_length()
            .is_some_and(|n| n > self.max_response as u64)
        {
            return Err(OtsError::Oversize);
        }
        let mut out = Vec::new();
        while let Some(chunk) = resp.chunk().await.map_err(map_err)? {
            if out.len() + chunk.len() > self.max_response {
                return Err(OtsError::Oversize);
            }
            out.extend_from_slice(&chunk);
        }
        Ok(out)
    }
}

impl Calendar for CalendarClient {
    async fn submit(&self, root: &[u8; 32]) -> Result<Vec<Receipt>, OtsError> {
        let mut receipts = Vec::new();
        let mut last = OtsError::Calendar;
        for base in &self.bases {
            match self.submit_one(base, root).await {
                Ok(r) => receipts.push(r),
                Err(e) => last = e,
            }
        }
        if receipts.is_empty() {
            Err(last)
        } else {
            Ok(receipts)
        }
    }

    async fn upgrade(&self, root: &[u8; 32], r: &Receipt) -> Result<Option<Vec<u8>>, OtsError> {
        let fragment = parse_fragment(root, &r.bytes)?;
        let proof = Proof {
            digest: *root,
            tree: fragment,
        };
        // The pool that issued the receipt does not keep the commitment; the calendar named in
        // the Pending attestation does.
        let (commitment, calendar) = verify(&proof, root)?
            .into_iter()
            .find_map(|x| match x.attestation {
                Attestation::Pending { url } => Some((x.message, url)),
                _ => None,
            })
            .ok_or(OtsError::Calendar)?;
        // The URL came from a remote answer: ask only calendars we already trust.
        if !self.knows(&calendar) {
            return Err(OtsError::Calendar);
        }
        let url = format!(
            "{}/timestamp/{}",
            calendar.trim_end_matches('/'),
            hex(&commitment)
        );
        let resp = self
            .http
            .get(url)
            .header("Accept", ACCEPT)
            .send()
            .await
            .map_err(map_err)?;
        if resp.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !resp.status().is_success() {
            return Err(OtsError::Calendar);
        }
        let bytes = self.read_bounded(resp).await?;
        // Real commitments are 44 bytes; the digest argument only fills the proof header.
        let answer = parse_fragment(&[0u8; 32], &bytes)?;
        let mut tree = proof.tree;
        if !graft(&mut tree, &answer) {
            return Err(OtsError::Calendar);
        }
        // No Bitcoin attestation in the answer: the calendar has nothing yet.
        if !has_bitcoin(&answer) {
            return Ok(None);
        }
        Ok(Some(serialize(&Proof {
            digest: *root,
            tree,
        })))
    }
}

/// Parse a bare timestamp fragment that starts from `start` by adding a header.
fn parse_fragment(start: &[u8; 32], fragment: &[u8]) -> Result<Node, OtsError> {
    let mut full = Vec::with_capacity(MAGIC.len() + 34 + fragment.len());
    full.extend_from_slice(MAGIC);
    full.push(VERSION as u8);
    full.push(TAG_SHA256);
    full.extend_from_slice(start);
    full.extend_from_slice(fragment);
    parse(&full).map(|p| p.tree)
}

/// Replace the first pending leaf, in tree order, with `answer`.
fn graft(node: &mut Node, answer: &Node) -> bool {
    match node {
        Node::Attest(Attestation::Pending { .. }) => {
            *node = answer.clone();
            true
        }
        Node::Attest(_) => false,
        Node::Step { next, .. } => graft(next, answer),
        Node::Fork(kids) => kids.iter_mut().any(|k| graft(k, answer)),
    }
}

fn has_bitcoin(node: &Node) -> bool {
    match node {
        Node::Attest(a) => matches!(a, Attestation::Bitcoin { .. }),
        Node::Step { next, .. } => has_bitcoin(next),
        Node::Fork(kids) => kids.iter().any(has_bitcoin),
    }
}

fn map_err(e: reqwest::Error) -> OtsError {
    if e.is_timeout() {
        OtsError::Timeout
    } else {
        OtsError::Calendar
    }
}

fn hex(bytes: &[u8]) -> String {
    hex::encode(bytes)
}
