pub(super) fn evaluate_comparison(
    left: &Value,
    op: BinaryOp,
    right: &Value,
) -> Result<Value, Error> {
    let result = match op {
        BinaryOp::Eq => equal_values(left, right)?,
        BinaryOp::Ne => !equal_values(left, right)?,
        BinaryOp::In => contains(right, left)?,
        BinaryOp::NotIn => !contains(right, left)?,
        BinaryOp::Gt => compare_ordered(left, right, std::cmp::Ordering::is_gt)?,
        BinaryOp::Gte => compare_ordered(left, right, std::cmp::Ordering::is_ge)?,
        BinaryOp::Lt => compare_ordered(left, right, std::cmp::Ordering::is_lt)?,
        BinaryOp::Lte => compare_ordered(left, right, std::cmp::Ordering::is_le)?,
        BinaryOp::Add
        | BinaryOp::Sub
        | BinaryOp::Mul
        | BinaryOp::Div
        | BinaryOp::Rem
        | BinaryOp::And
        | BinaryOp::Or => unreachable!("non-comparison operators are handled earlier"),
    };

    Ok(Value::Bool(result))
}

fn contains(collection: &Value, expected: &Value) -> Result<bool, Error> {
    let Value::Array(values) = collection else {
        return Err(eval_error(format!(
            "membership requires an array, found {}",
            type_name(collection)
        )));
    };

    for value in values {
        if equal_values(value, expected)? {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn equal_values(left: &Value, right: &Value) -> Result<bool, Error> {
    enum Frame<'a> {
        Values(&'a Value, &'a Value),
        Array {
            left: &'a [Value],
            right: &'a [Value],
            index: usize,
        },
        Object {
            left: serde_json::map::Iter<'a>,
            right: &'a serde_json::Map<String, Value>,
        },
    }

    let mut pending = vec![Frame::Values(left, right)];

    while let Some(frame) = pending.pop() {
        let Frame::Values(left, right) = frame else {
            match frame {
                Frame::Array { left, right, index } => {
                    if index < left.len() {
                        pending.push(Frame::Array {
                            left,
                            right,
                            index: index + 1,
                        });
                        pending.push(Frame::Values(&left[index], &right[index]));
                    }
                }
                Frame::Object { mut left, right } => {
                    if let Some((key, left_value)) = left.next() {
                        let Some(right_value) = right.get(key) else {
                            return Ok(false);
                        };
                        pending.push(Frame::Object { left, right });
                        pending.push(Frame::Values(left_value, right_value));
                    }
                }
                Frame::Values(_, _) => unreachable!("value frames are handled above"),
            }
            continue;
        };

        match (left, right) {
            (Value::Number(left), Value::Number(right)) => {
                if compare_numbers(left, right)? != std::cmp::Ordering::Equal {
                    return Ok(false);
                }
            }
            (Value::Null, Value::Null) => {}
            (Value::Bool(left), Value::Bool(right)) => {
                if left != right {
                    return Ok(false);
                }
            }
            (Value::String(left), Value::String(right)) => {
                if left != right {
                    return Ok(false);
                }
            }
            (Value::Array(left), Value::Array(right)) => {
                if left.len() != right.len() {
                    return Ok(false);
                }
                pending.push(Frame::Array {
                    left,
                    right,
                    index: 0,
                });
            }
            (Value::Object(left), Value::Object(right)) => {
                if left.len() != right.len() || left.keys().any(|key| !right.contains_key(key)) {
                    return Ok(false);
                }
                pending.push(Frame::Object {
                    left: left.iter(),
                    right,
                });
            }
            _ => {
                return Err(eval_error(format!(
                    "cannot compare {} and {} for equality",
                    type_name(left),
                    type_name(right)
                )));
            }
        }
    }

    Ok(true)
}

fn compare_ordered(
    left: &Value,
    right: &Value,
    check: impl FnOnce(std::cmp::Ordering) -> bool,
) -> Result<bool, Error> {
    match (left, right) {
        (Value::Number(left), Value::Number(right)) => {
            let ordering = compare_numbers(left, right)?;
            Ok(check(ordering))
        }
        (Value::String(left), Value::String(right)) => Ok(check(left.cmp(right))),
        _ => Err(eval_error(format!(
            "cannot compare {} and {}",
            type_name(left),
            type_name(right)
        ))),
    }
}
use serde_json::Value;

use super::ast::BinaryOp;
use super::number::compare_numbers;
use super::value::{eval_error, type_name};
use crate::error::Error;
