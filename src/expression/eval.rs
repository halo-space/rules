use std::collections::HashMap;

use serde_json::Value;

use super::ast::{BinaryOp, Expr, Path, UnaryOp};
use crate::error::{Error, ErrorCode};

pub(crate) type Scope = HashMap<String, Value>;

pub(crate) fn evaluate(expr: &Expr, scope: &Scope) -> Result<Value, Error> {
    match expr {
        Expr::Literal(value) => Ok(value.clone()),
        Expr::Path(path) => evaluate_path(path, scope),
        Expr::Unary { op, expr } => evaluate_unary(*op, expr, scope),
        Expr::Binary { left, op, right } => evaluate_binary(left, *op, right, scope),
    }
}

fn evaluate_path(path: &Path, scope: &Scope) -> Result<Value, Error> {
    let mut current = scope.get(&path.root).cloned().unwrap_or(Value::Null);

    for field in &path.fields {
        match current {
            Value::Object(map) => {
                current = map.get(field).cloned().unwrap_or(Value::Null);
            }
            Value::Null => {
                return Ok(Value::Null);
            }
            other => {
                return Err(eval_error(format!(
                    "cannot access field `{field}` on {}",
                    type_name(&other)
                )));
            }
        }
    }

    Ok(current)
}

fn evaluate_unary(op: UnaryOp, expr: &Expr, scope: &Scope) -> Result<Value, Error> {
    let value = evaluate(expr, scope)?;
    match op {
        UnaryOp::Not => Ok(Value::Bool(!as_bool(&value)?)),
    }
}

fn evaluate_binary(left: &Expr, op: BinaryOp, right: &Expr, scope: &Scope) -> Result<Value, Error> {
    match op {
        BinaryOp::And => {
            let left = evaluate(left, scope)?;
            if !as_bool(&left)? {
                return Ok(Value::Bool(false));
            }

            let right = evaluate(right, scope)?;
            Ok(Value::Bool(as_bool(&right)?))
        }
        BinaryOp::Or => {
            let left = evaluate(left, scope)?;
            if as_bool(&left)? {
                return Ok(Value::Bool(true));
            }

            let right = evaluate(right, scope)?;
            Ok(Value::Bool(as_bool(&right)?))
        }
        _ => {
            let left = evaluate(left, scope)?;
            let right = evaluate(right, scope)?;
            evaluate_comparison(&left, op, &right)
        }
    }
}

fn evaluate_comparison(left: &Value, op: BinaryOp, right: &Value) -> Result<Value, Error> {
    let result = match op {
        BinaryOp::Eq => equal_values(left, right)?,
        BinaryOp::Ne => !equal_values(left, right)?,
        BinaryOp::Gt => compare_ordered(left, right, std::cmp::Ordering::is_gt)?,
        BinaryOp::Gte => compare_ordered(left, right, std::cmp::Ordering::is_ge)?,
        BinaryOp::Lt => compare_ordered(left, right, std::cmp::Ordering::is_lt)?,
        BinaryOp::Lte => compare_ordered(left, right, std::cmp::Ordering::is_le)?,
        BinaryOp::And | BinaryOp::Or => unreachable!("logical operators are handled earlier"),
    };

    Ok(Value::Bool(result))
}

fn equal_values(left: &Value, right: &Value) -> Result<bool, Error> {
    match (left, right) {
        (Value::Number(left), Value::Number(right)) => {
            Ok(compare_numbers(left, right)? == std::cmp::Ordering::Equal)
        }
        (Value::Null, Value::Null)
        | (Value::Bool(_), Value::Bool(_))
        | (Value::String(_), Value::String(_))
        | (Value::Array(_), Value::Array(_))
        | (Value::Object(_), Value::Object(_)) => Ok(left == right),
        _ => Err(eval_error(format!(
            "cannot compare {} and {} for equality",
            type_name(left),
            type_name(right)
        ))),
    }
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

fn compare_numbers(
    left: &serde_json::Number,
    right: &serde_json::Number,
) -> Result<std::cmp::Ordering, Error> {
    if let (Some(left), Some(right)) = (left.as_i64(), right.as_i64()) {
        return Ok(left.cmp(&right));
    }
    if let (Some(left), Some(right)) = (left.as_u64(), right.as_u64()) {
        return Ok(left.cmp(&right));
    }
    if let (Some(left), Some(right)) = (left.as_i64(), right.as_u64()) {
        return Ok(if left.is_negative() {
            std::cmp::Ordering::Less
        } else {
            left.unsigned_abs().cmp(&right)
        });
    }
    if let (Some(left), Some(right)) = (left.as_u64(), right.as_i64()) {
        return Ok(if right.is_negative() {
            std::cmp::Ordering::Greater
        } else {
            left.cmp(&right.unsigned_abs())
        });
    }

    match (integer(left), integer(right)) {
        (Some(left), None) => compare_integer_float(left, number_as_f64(right)?),
        (None, Some(right)) => {
            compare_integer_float(right, number_as_f64(left)?).map(std::cmp::Ordering::reverse)
        }
        (None, None) => number_as_f64(left)?
            .partial_cmp(&number_as_f64(right)?)
            .ok_or_else(|| eval_error("number comparison failed")),
        (Some(_), Some(_)) => unreachable!("integer pairs are handled above"),
    }
}

#[derive(Debug, Clone, Copy)]
enum Integer {
    Signed(i64),
    Unsigned(u64),
}

fn integer(number: &serde_json::Number) -> Option<Integer> {
    number
        .as_i64()
        .map(Integer::Signed)
        .or_else(|| number.as_u64().map(Integer::Unsigned))
}

fn number_as_f64(number: &serde_json::Number) -> Result<f64, Error> {
    number
        .as_f64()
        .filter(|value| value.is_finite())
        .ok_or_else(|| eval_error("invalid floating-point number"))
}

fn compare_integer_float(integer: Integer, float: f64) -> Result<std::cmp::Ordering, Error> {
    if !float.is_finite() {
        return Err(eval_error("invalid floating-point number"));
    }

    Ok(match integer {
        Integer::Signed(integer) => compare_i64_float(integer, float),
        Integer::Unsigned(integer) => compare_u64_float(integer, float),
    })
}

fn compare_i64_float(integer: i64, float: f64) -> std::cmp::Ordering {
    const I64_MIN_F64: f64 = -9_223_372_036_854_775_808.0;
    const I64_MAX_EXCLUSIVE_F64: f64 = 9_223_372_036_854_775_808.0;

    if float < I64_MIN_F64 {
        return std::cmp::Ordering::Greater;
    }
    if float >= I64_MAX_EXCLUSIVE_F64 {
        return std::cmp::Ordering::Less;
    }

    // The bounds above guarantee the truncated value is representable as i64.
    #[allow(clippy::cast_possible_truncation)]
    let truncated = float.trunc() as i64;
    compare_integral_float(integer.cmp(&truncated), float)
}

fn compare_u64_float(integer: u64, float: f64) -> std::cmp::Ordering {
    const U64_MAX_EXCLUSIVE_F64: f64 = 18_446_744_073_709_551_616.0;

    if float < 0.0 {
        return std::cmp::Ordering::Greater;
    }
    if float >= U64_MAX_EXCLUSIVE_F64 {
        return std::cmp::Ordering::Less;
    }

    // The bounds above guarantee a non-negative value representable as u64.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let truncated = float.trunc() as u64;
    compare_integral_float(integer.cmp(&truncated), float)
}

fn compare_integral_float(integer_ordering: std::cmp::Ordering, float: f64) -> std::cmp::Ordering {
    if integer_ordering != std::cmp::Ordering::Equal {
        return integer_ordering;
    }

    if float.fract() == 0.0 {
        std::cmp::Ordering::Equal
    } else if float.is_sign_positive() {
        std::cmp::Ordering::Less
    } else {
        std::cmp::Ordering::Greater
    }
}

fn as_bool(value: &Value) -> Result<bool, Error> {
    value
        .as_bool()
        .ok_or_else(|| eval_error(format!("expected boolean, found {}", type_name(value))))
}

fn eval_error(message: impl Into<String>) -> Error {
    Error::new(ErrorCode::ExpressionEvalError, message)
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}
