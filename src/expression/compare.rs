use serde_json::Value;

use super::ast::BinaryOp;
use super::equality;
use super::number::compare_numbers;
use super::value::{eval_error, type_name};
use crate::Error;

pub(super) fn evaluate(left: &Value, op: BinaryOp, right: &Value) -> Result<Value, Error> {
    let result = match op {
        BinaryOp::Eq => equality::equal(left, right)?,
        BinaryOp::Ne => !equality::equal(left, right)?,
        BinaryOp::In => membership(right, left)?,
        BinaryOp::NotIn => !membership(right, left)?,
        BinaryOp::Gt => ordered(left, right, std::cmp::Ordering::is_gt)?,
        BinaryOp::Gte => ordered(left, right, std::cmp::Ordering::is_ge)?,
        BinaryOp::Lt => ordered(left, right, std::cmp::Ordering::is_lt)?,
        BinaryOp::Lte => ordered(left, right, std::cmp::Ordering::is_le)?,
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

fn membership(collection: &Value, expected: &Value) -> Result<bool, Error> {
    let Value::Array(values) = collection else {
        return Err(eval_error(format!(
            "membership requires an array, found {}",
            type_name(collection)
        )));
    };

    equality::contains(values, expected)
}

fn ordered(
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
