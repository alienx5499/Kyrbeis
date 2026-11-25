//! Test support for the fake Port: RFC 8785 style canonical JSON and an RFC 6962 Merkle tree
//! (leaf = SHA-256(0x00 || JCS), node = SHA-256(0x01 || left || right)). Written to match
//! `skeleton/vectors/vectors.json`; it depends on no skeleton crate. Test code only.
use serde_json::Value;
use sha2::{Digest, Sha256};

pub fn hex(bytes: &[u8]) -> String {
    hex::encode(bytes)
}

pub fn unhex(text: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).expect("hex");
    }
    out
}

/// Compose one base letter with one combining mark (Latin letters used by test data only).
fn compose(base: char, mark: char) -> Option<char> {
    const TABLE: &[(char, char, char)] = &[
        ('a', '\u{300}', 'à'),
        ('a', '\u{301}', 'á'),
        ('a', '\u{302}', 'â'),
        ('a', '\u{303}', 'ã'),
        ('a', '\u{308}', 'ä'),
        ('a', '\u{30A}', 'å'),
        ('c', '\u{327}', 'ç'),
        ('e', '\u{300}', 'è'),
        ('e', '\u{301}', 'é'),
        ('e', '\u{302}', 'ê'),
        ('e', '\u{308}', 'ë'),
        ('i', '\u{300}', 'ì'),
        ('i', '\u{301}', 'í'),
        ('i', '\u{302}', 'î'),
        ('i', '\u{308}', 'ï'),
        ('n', '\u{303}', 'ñ'),
        ('o', '\u{300}', 'ò'),
        ('o', '\u{301}', 'ó'),
        ('o', '\u{302}', 'ô'),
        ('o', '\u{303}', 'õ'),
        ('o', '\u{308}', 'ö'),
        ('u', '\u{300}', 'ù'),
        ('u', '\u{301}', 'ú'),
        ('u', '\u{302}', 'û'),
        ('u', '\u{308}', 'ü'),
    ];
    TABLE
        .iter()
        .find(|(b, m, _)| *b == base && *m == mark)
        .map(|t| t.2)
}

/// Partial NFC for test data: composes the Latin base + mark pairs in `compose`, nothing else.
/// This crate may not take a normalisation dependency (no new runtime dependency).
fn nfc(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match out.pop() {
            Some(prev) => match compose(prev, c) {
                Some(joined) => out.push(joined),
                None => {
                    out.push(prev);
                    out.push(c);
                }
            },
            None => out.push(c),
        }
    }
    out
}

/// Canonical JSON: strings and keys NFC (partial, see `nfc`), keys sorted by UTF-16 code
/// units, integers only.
pub fn jcs(value: &Value) -> String {
    match value {
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(jcs).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Object(map) => {
            let mut entries: Vec<(String, &Value)> = map.iter().map(|(k, v)| (nfc(k), v)).collect();
            entries.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
            let parts: Vec<String> = entries
                .into_iter()
                .map(|(k, v)| format!("{}:{}", Value::String(k), jcs(v)))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::String(s) => Value::String(nfc(s)).to_string(),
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

#[cfg(test)]
mod tests {
    #[test]
    fn hex_is_lowercase_two_digits_per_byte() {
        assert_eq!(super::hex(&[0x00, 0x0f, 0xa5, 0xff, 0x10]), "000fa5ff10");
        assert_eq!(super::hex(&[]), "");
    }
}
