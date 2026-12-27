use std::iter::Zip;
use std::slice;

use serde_json::Value;

use super::number;
use super::value::{eval_error, type_name};
use crate::Error;

mod list;
mod object;

pub(super) use list::{List, equal};
use object::Fields;

fn contains(values: &[Value], expected: &Value) -> Result<bool, Error> {
    let mut stack = Stack::default();
    for value in values {
        if compare(value, expected, &mut stack)? {
            return Ok(true);
        }
    }
    Ok(false)
}

#[derive(Default)]
struct Stack<'a> {
    frames: Vec<Frame<'a>>,
    keys: Vec<&'a String>,
}

enum Frame<'a> {
    Array(Zip<slice::Iter<'a, Value>, slice::Iter<'a, Value>>),
    Object(Fields<'a>),
}

impl<'a> Stack<'a> {
    fn next(&mut self) -> Option<(&'a Value, &'a Value)> {
        while let Some(frame) = self.frames.last_mut() {
            let pair = match frame {
                Frame::Array(items) => items.next(),
                Frame::Object(fields) => fields.next(&mut self.keys),
            };
            if pair.is_some() {
                return pair;
            }
            self.frames.pop();
        }
        None
    }
}

fn compare<'a>(
    mut left: &'a Value,
    mut right: &'a Value,
    stack: &mut Stack<'a>,
) -> Result<bool, Error> {
    // An earlier mismatch can leave siblings pending. Keep only the capacity.
    stack.frames.clear();
    stack.keys.clear();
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
                    stack.frames.push(Frame::Array(a.iter().zip(b)));
                }
            }
            (Value::Object(a), Value::Object(b)) => {
                let Some(fields) = Fields::pair(a, b, &mut stack.keys) else {
                    return Ok(false);
                };
                if !a.is_empty() {
                    stack.frames.push(Frame::Object(fields));
                }
            }
            _ => {
                return Err(mismatch(type_name(left), type_name(right)));
            }
        }

        let Some(pair) = stack.next() else {
            return Ok(true);
        };
        (left, right) = pair;
    }
}

fn mismatch(left: &str, right: &str) -> Error {
    eval_error(format!("cannot compare {left} and {right} for equality"))
}
