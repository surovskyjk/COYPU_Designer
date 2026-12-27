//! The fingerprint of the inputs: SHA-256 over a canonical text. `docs/data-contracts/exchange.md` gives the rules and
//! `tools/fingerprint.py` a second implementation; CI compares the two.

use core::fmt::Write;

use serde_json::Value;
use sha2::{Digest, Sha256};

/// Members that change nothing in a result, wherever they stand.
const LEFT_OUT: [&str; 4] = ["application", "name", "revision", "sources"];

/// The fingerprint as 64 lowercase hexadecimal characters.
pub(crate) fn of(value: &Value) -> String {
    let mut text = String::new();
    canonical(value, &mut text);
    hexadecimal(&Sha256::digest(text.as_bytes()))
}

/// Bytes as lowercase hexadecimal characters.
pub(crate) fn hexadecimal(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(2 * bytes.len());
    for byte in bytes {
        // Writing to a string cannot fail.
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn canonical(value: &Value, out: &mut String) {
    match value {
        Value::Object(members) => {
            let mut members: Vec<_> = members
                .iter()
                .filter(|(key, _)| !LEFT_OUT.contains(&key.as_str()))
                .collect();
            members.sort_by(|a, b| a.0.cmp(b.0));
            out.push('{');
            for (i, (key, member)) in members.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                string(key, out);
                out.push(':');
                canonical(member, out);
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                canonical(item, out);
            }
            out.push(']');
        }
        Value::Number(number) => {
            // The bits, so that 60, 60.0 and 6e1 are one number and no rule for printing is needed. Adding zero
            // turns -0 into 0.
            let number = number.as_f64().unwrap_or(f64::NAN) + 0.0;
            let _ = write!(out, "#{:016x}", number.to_bits());
        }
        Value::String(text) => string(text, out),
        Value::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
        Value::Null => out.push_str("null"),
    }
}

fn string(text: &str, out: &mut String) {
    out.push_str(&Value::from(text).to_string());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fingerprint(text: &str) -> String {
        of(&serde_json::from_str(text).unwrap())
    }

    #[test]
    fn the_canonical_text_is_as_documented() {
        let mut text = String::new();
        let value: Value =
            serde_json::from_str(r#"{"b": [1, -0.0, true], "name": "x", "a": "č\n\"", "revision": 3}"#)
                .unwrap();
        canonical(&value, &mut text);
        assert_eq!(
            text,
            r##"{"a":"č\n\"","b":[#3ff0000000000000,#0000000000000000,true]}"##
        );
    }

    #[test]
    fn only_what_changes_a_result_changes_the_fingerprint() {
        let base = fingerprint(r#"{"unit": "MPa", "value": 60}"#);
        assert_eq!(base, fingerprint(r#"{"value":6.0e1,"unit":"MPa"}"#));
        assert_eq!(
            base,
            fingerprint(r#"{"value": 60, "unit": "MPa", "name": "gravel", "revision": 9, "sources": []}"#)
        );
        assert_ne!(
            base,
            fingerprint(r#"{"value": 60.00000000000001, "unit": "MPa"}"#)
        );
        assert_ne!(base, fingerprint(r#"{"value": 60, "unit": "kPa"}"#));
    }
}
