//! Compare typed output in order. Only materialize JSON for the first unequal row.
use std::fmt::Write;

use serde::Serialize;
use serde_json::Value;

use crate::Result;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Diff {
    path: String,
    rule_id: Option<String>,
    expected: String,
    actual: String,
}

impl Diff {
    pub fn new(path: &str, rule: Option<&str>, expected: &Value, actual: &Value) -> Self {
        Self::between(path.to_owned(), rule, Some(expected), Some(actual))
    }

    fn between<'a>(
        mut path: String,
        rule: Option<&str>,
        mut left: Option<&'a Value>,
        mut right: Option<&'a Value>,
    ) -> Self {
        // Descend only through the first difference, preserving missing vs JSON null.
        loop {
            match (left, right) {
                (Some(Value::Array(a)), Some(Value::Array(b))) => {
                    let Some((i, a, b)) = first(a, b) else { break };
                    let _ = write!(path, "[{i}]");
                    left = a;
                    right = b;
                }
                (Some(Value::Object(a)), Some(Value::Object(b))) => {
                    let Some(key) = a
                        .keys()
                        .chain(b.keys())
                        .filter(|k| a.get(*k) != b.get(*k))
                        .min()
                    else {
                        break;
                    };
                    field(&mut path, key);
                    left = a.get(key);
                    right = b.get(key);
                }
                _ => break,
            }
        }
        Self {
            path,
            rule_id: rule.map(str::to_owned),
            expected: preview(left),
            actual: preview(right),
        }
    }
}

fn first<'a, T: PartialEq>(
    expected: &'a [T],
    actual: impl IntoIterator<Item = &'a T>,
) -> Option<(usize, Option<&'a T>, Option<&'a T>)> {
    let mut actual = actual.into_iter();
    // One extra read catches an unexpected trailing item.
    for index in 0..=expected.len() {
        let left = expected.get(index);
        let right = actual.next();
        if left != right {
            return Some((index, left, right));
        }
    }
    None
}

pub fn rows<'a, T: PartialEq + Serialize>(
    channel: &str,
    expected: &'a [T],
    actual: impl IntoIterator<Item = &'a T>,
    owner: impl FnOnce(usize) -> Option<&'a str>,
) -> Result<Option<Diff>> {
    let Some((index, left, right)) = first(expected, actual) else {
        return Ok(None);
    };
    let left = left.map(serde_json::to_value).transpose()?;
    let right = right.map(serde_json::to_value).transpose()?;
    Ok(Some(Diff::between(
        format!("{channel}[{index}]"),
        owner(index),
        left.as_ref(),
        right.as_ref(),
    )))
}

pub fn field(path: &mut String, key: &str) {
    if !key.is_empty()
        && key.bytes().enumerate().all(|(i, ch)| {
            ch == b'_' || ch.is_ascii_alphabetic() || (i != 0 && ch.is_ascii_digit())
        })
    {
        path.push('.');
        path.push_str(key);
    } else {
        path.push('[');
        path.push_str(&Value::String(key.to_owned()).to_string());
        path.push(']');
    }
}

pub fn preview<T: Serialize>(value: Option<&T>) -> String {
    let Some(value) = value else {
        return "<missing>".to_owned();
    };
    // Write only the prefix even if an entire large record is missing.
    let mut bytes = [0; 160];
    let mut remaining = &mut bytes[..];
    let clipped = serde_json::to_writer(&mut remaining, value).is_err();
    let available = remaining.len();
    let mut text = String::from_utf8_lossy(&bytes[..bytes.len() - available]).into_owned();
    if clipped {
        text.truncate(text.floor_char_boundary(bytes.len() - 3));
        text.push_str("...");
    }
    text
}
