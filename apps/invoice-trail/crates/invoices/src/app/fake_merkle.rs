//! Test support for the fake Port: RFC 8785 style canonical JSON and an RFC 6962 Merkle tree
//! (leaf = SHA-256(0x00 || JCS), node = SHA-256(0x01 || left || right)). Written to match
//! `skeleton/vectors/vectors.json`; it depends on no skeleton crate. Test code only.
use serde_json::Value;
use sha2::{Digest, Sha256};

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn unhex(text: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).expect("hex");
    }
    out
}

/// Canonical JSON: keys sorted by UTF-16 code units, integers only (test data is ASCII).
pub fn jcs(value: &Value) -> String {
    match value {
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(jcs).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            let parts: Vec<String> = keys
                .iter()
                .map(|k| format!("{}:{}", Value::String((*k).clone()), jcs(&map[*k])))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        other => other.to_string(),
    }
}

/// Leaf hash of a preimage: SHA-256(0x00 || JCS(preimage)).
pub fn leaf_of(preimage: &Value) -> String {
    let mut h = Sha256::new();
    h.update([0u8]);
    h.update(jcs(preimage).as_bytes());
    hex(&h.finalize())
}

pub fn node(left: &str, right: &str) -> String {
    let mut h = Sha256::new();
    h.update([1u8]);
    h.update(unhex(left));
    h.update(unhex(right));
    hex(&h.finalize())
}

fn split(n: usize) -> usize {
    let mut k = 1;
    while k * 2 < n {
        k *= 2;
    }
    k
}

/// Merkle tree hash of leaf hashes; the empty tree is SHA-256 of the empty string.
pub fn root(leaves: &[String]) -> String {
    match leaves.len() {
        0 => hex(&Sha256::digest(b"")),
        1 => leaves[0].clone(),
        n => {
            let k = split(n);
            node(&root(&leaves[..k]), &root(&leaves[k..]))
        }
    }
}

/// Audit path of leaf `index`, bottom-up, in a tree over `leaves`.
pub fn audit_path(index: usize, leaves: &[String]) -> Vec<String> {
    let n = leaves.len();
    if n <= 1 {
        return Vec::new();
    }
    let k = split(n);
    if index < k {
        let mut path = audit_path(index, &leaves[..k]);
        path.push(root(&leaves[k..]));
        path
    } else {
        let mut path = audit_path(index - k, &leaves[k..]);
        path.push(root(&leaves[..k]));
        path
    }
}
