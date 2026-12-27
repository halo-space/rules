use std::iter::Zip;
use std::slice;

use serde_json::{Map, Value, map};

use super::number;
use super::value::{eval_error, type_name};
use crate::Error;

mod list;
pub(super) use list::List;

pub(super) fn equal(left: &Value, right: &Value) -> Result<bool, Error> {
    compare(left, right, &mut Vec::new())
}

fn contains(values: &[Value], expected: &Value) -> Result<bool, Error> {
    let mut stack = Vec::new();
    for value in values {
        if compare(value, expected, &mut stack)? {
            return Ok(true);
        }
    }
    Ok(false)
}

enum Frame<'a> {
    Array(Zip<slice::Iter<'a, Value>, slice::Iter<'a, Value>>),
    Object(map::Iter<'a>, &'a Map<String, Value>),
}

impl<'a> Frame<'a> {
    fn next(&mut self) -> Option<(&'a Value, &'a Value)> {
        match self {
            Self::Array(items) => items.next(),
            // Both key sets were checked before comparing any values.
            Self::Object(fields, right) => fields.next().map(|(key, value)| (value, &right[key])),
        }
    }
}

fn compare<'a>(
    mut left: &'a Value,
    mut right: &'a Value,
    stack: &mut Vec<Frame<'a>>,
) -> Result<bool, Error> {
    // An earlier mismatch can leave siblings pending. Keep only the capacity.
    stack.clear();
    loop {
        match (left, right) {
            (Value::Number(a), Value::Number(b)) => {
                if !number::compare(a, b)?.is_eq() {
                    return Ok(false);
                }
            }
            (Value::Null, Value::Null) => {}
            (Value::Bool(a), Value::Bool(b)) => {
                if a != b {
                    return Ok(false);
                }
            }
            (Value::String(a), Value::String(b)) => {
                if a != b {
                    return Ok(false);
                }
            }
            (Value::Array(a), Value::Array(b)) => {
                if a.len() != b.len() {
                    return Ok(false);
                }
                if !a.is_empty() {
                    stack.push(Frame::Array(a.iter().zip(b)));
                }
            }
            (Value::Object(a), Value::Object(b)) => {
                if a.len() != b.len() || a.keys().any(|key| !b.contains_key(key)) {
                    return Ok(false);
                }
                if !a.is_empty() {
                    stack.push(Frame::Object(a.iter(), b));
                }
            }
            _ => {
                return Err(mismatch(type_name(left), type_name(right)));
            }
        }

        loop {
            let Some(frame) = stack.last_mut() else {
                return Ok(true);
            };
            if let Some(pair) = frame.next() {
                (left, right) = pair;
                break;
            }
            stack.pop();
        }
    }
}

fn mismatch(left: &str, right: &str) -> Error {
    eval_error(format!("cannot compare {left} and {right} for equality"))
}
