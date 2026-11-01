use crate::error::HashError;
use crate::preimage::{Op, PreimageInput, validate_document_id, validate_op_data};
use serde_json::Value;
use std::borrow::Cow;
use unicode_normalization::UnicodeNormalization;

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// Serialize preimage to canonical JSON bytes per RFC 8785.
pub fn canonical_preimage(input: &PreimageInput) -> Result<Vec<u8>, HashError> {
    validate_document_id(&input.document_id)?;
    validate_op_data(&input.op, &input.data)?;

    check_u64_range(u64::from(input.v))?;
    check_u64_range(input.seq)?;
    check_u64_range(input.block_height)?;
    check_u64_range(input.version)?;

    let mut out = String::with_capacity(256);
    out.push('{');

    // Keys in UTF-16 order: block_height, data, document_id, ledger, meta, op, seq, table, v, version
    write_key_colon(&mut out, "block_height");
    out.push_str(&input.block_height.to_string());
    out.push(',');

    write_key_colon(&mut out, "data");
    match &input.data {
        Some(v) => write_value(&mut out, v)?,
        None => out.push_str("null"),
    }
    out.push(',');

    write_key_colon(&mut out, "document_id");
    write_string(&mut out, &input.document_id);
    out.push(',');

    write_key_colon(&mut out, "ledger");
    write_string(&mut out, &input.ledger);
    out.push(',');

    write_key_colon(&mut out, "meta");
    out.push('{');
    write_key_colon(&mut out, "actor");
    write_string(&mut out, &input.meta.actor);
    out.push(',');
    write_key_colon(&mut out, "at");
    write_string(&mut out, &input.meta.at);
    out.push(',');
    write_key_colon(&mut out, "reason");
    match &input.meta.reason {
        Some(r) => write_string(&mut out, r),
        None => out.push_str("null"),
    }
    out.push('}');
    out.push(',');

    write_key_colon(&mut out, "op");
    let op_str = match input.op {
        Op::Put => "put",
        Op::Delete => "delete",
    };
    write_string_raw(&mut out, op_str);
    out.push(',');

    write_key_colon(&mut out, "seq");
    out.push_str(&input.seq.to_string());
    out.push(',');

    write_key_colon(&mut out, "table");
    write_string(&mut out, &input.table);
    out.push(',');

    write_key_colon(&mut out, "v");
    out.push_str(&input.v.to_string());
    out.push(',');

    write_key_colon(&mut out, "version");
    out.push_str(&input.version.to_string());

    out.push('}');
    Ok(out.into_bytes())
}

fn write_key_colon(out: &mut String, key: &str) {
    out.push('"');
    out.push_str(key);
    out.push_str("\":");
}

fn check_u64_range(n: u64) -> Result<(), HashError> {
    if n > MAX_SAFE_INTEGER {
        return Err(HashError::IntegerOutOfRange);
    }
    Ok(())
}

fn write_value(out: &mut String, value: &Value) -> Result<(), HashError> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if n.is_f64() {
                return Err(HashError::FloatNotAllowed);
            }
            if let Some(i) = n.as_i64() {
                let abs_val = i.unsigned_abs();
                if abs_val > MAX_SAFE_INTEGER {
                    return Err(HashError::IntegerOutOfRange);
                }
                out.push_str(&i.to_string());
            } else if let Some(u) = n.as_u64() {
                if u > MAX_SAFE_INTEGER {
                    return Err(HashError::IntegerOutOfRange);
                }
                out.push_str(&u.to_string());
            } else {
                return Err(HashError::FloatNotAllowed);
            }
        }
        Value::String(s) => write_string(out, s),
        Value::Array(arr) => {
            out.push('[');
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(out, item)?;
            }
            out.push(']');
        }
        Value::Object(obj) => write_object(out, obj)?,
    }
    Ok(())
}

fn write_object(out: &mut String, map: &serde_json::Map<String, Value>) -> Result<(), HashError> {
    let mut entries: Vec<(Cow<'_, str>, &Value)> = map.iter().map(|(k, v)| (nfc(k), v)).collect();
    entries.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));

    if entries.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err(HashError::DuplicateKeyAfterNormalization);
    }

    out.push('{');
    for (i, (key, value)) in entries.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write_string_raw(out, key);
        out.push(':');
        write_value(out, value)?;
    }
    out.push('}');
    Ok(())
}

fn nfc(s: &str) -> Cow<'_, str> {
    if unicode_normalization::is_nfc(s) {
        Cow::Borrowed(s)
    } else {
        Cow::Owned(s.nfc().collect())
    }
}

fn write_string(out: &mut String, s: &str) {
    let normalized = nfc(s);
    write_string_raw(out, &normalized);
}

fn write_string_raw(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let code = u32::from(c);
                out.push_str("\\u00");
                let hi = char::from_digit(code >> 4, 16).unwrap_or('0');
                let lo = char::from_digit(code & 0xF, 16).unwrap_or('0');
                out.push(hi);
                out.push(lo);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}
