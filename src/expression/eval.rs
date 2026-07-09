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
        BinaryOp::Eq => left == right,
        BinaryOp::Ne => left != right,
        BinaryOp::Gt => compare_ordered(left, right, std::cmp::Ordering::is_gt)?,
        BinaryOp::Gte => compare_ordered(left, right, std::cmp::Ordering::is_ge)?,
        BinaryOp::Lt => compare_ordered(left, right, std::cmp::Ordering::is_lt)?,
        BinaryOp::Lte => compare_ordered(left, right, std::cmp::Ordering::is_le)?,
        BinaryOp::And | BinaryOp::Or => unreachable!("logical operators are handled earlier"),
    };

    Ok(Value::Bool(result))
}

fn compare_ordered(
    left: &Value,
    right: &Value,
    check: impl FnOnce(std::cmp::Ordering) -> bool,
) -> Result<bool, Error> {
    match (left, right) {
        (Value::Number(left), Value::Number(right)) => {
            let left = left
                .as_f64()
                .ok_or_else(|| eval_error("invalid left number"))?;
            let right = right
                .as_f64()
                .ok_or_else(|| eval_error("invalid right number"))?;
            let ordering = left
                .partial_cmp(&right)
                .ok_or_else(|| eval_error("number comparison failed"))?;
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
