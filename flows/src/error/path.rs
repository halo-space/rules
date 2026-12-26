use std::fmt::Write;

use serde_json::Value;

/// Append a JSON field without confusing a literal key with a nested path.
pub(crate) fn field(path: &mut String, key: &str) {
    let mut bytes = key.bytes();
    if bytes
        .next()
        .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        if !path.is_empty() {
            path.push('.');
        }
        path.push_str(key);
    } else {
        let _ = write!(path, "[{}]", Value::String(key.to_owned()));
    }
}
