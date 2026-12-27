use serde_json::Value;

use super::ast::BinaryOp;
use super::equality;
use super::number;
use super::operand::Operand;
use super::value::{eval_error, type_name};
use crate::Error;

pub(super) fn evaluate(
    left: Operand<'_, '_>,
    op: BinaryOp,
    right: Operand<'_, '_>,
) -> Result<Value, Error> {
    let result = match op {
        BinaryOp::In => membership(&right, &left)?,
        BinaryOp::NotIn => !membership(&right, &left)?,
        BinaryOp::Eq => equality::equal(&left.resolve(), &right.resolve())?,
        BinaryOp::Ne => !equality::equal(&left.resolve(), &right.resolve())?,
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

fn membership(collection: &Operand<'_, '_>, needle: &Operand<'_, '_>) -> Result<bool, Error> {
    let list = equality::List::read(collection).ok_or_else(|| {
        eval_error(format!(
            "membership requires an array, found {}",
            collection.kind()
        ))
    })?;
    list.contains(needle)
}

fn ordered(
    left: Operand<'_, '_>,
    right: Operand<'_, '_>,
    check: impl FnOnce(std::cmp::Ordering) -> bool,
) -> Result<bool, Error> {
    match (left.resolve().as_ref(), right.resolve().as_ref()) {
        (Value::Number(left), Value::Number(right)) => {
            let ordering = number::compare(left, right)?;
            Ok(check(ordering))
        }
        (Value::String(left), Value::String(right)) => Ok(check(left.cmp(right))),
        (left, right) => Err(eval_error(format!(
            "cannot compare {} and {}",
            type_name(left),
            type_name(right)
        ))),
    }
}
