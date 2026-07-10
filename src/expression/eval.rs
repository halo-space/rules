use std::collections::HashMap;

use chrono::DateTime;
use serde_json::{Number, Value};

use super::ast::{BinaryOp, Builtin, Expr, Path, UnaryOp};
use crate::error::{Error, ErrorCode};

pub(crate) type Scope = HashMap<String, Value>;

pub(crate) fn evaluate(expr: &Expr, scope: &Scope) -> Result<Value, Error> {
    match expr {
        Expr::Literal(value) => Ok(value.clone()),
        Expr::Array(items) => items
            .iter()
            .map(|item| evaluate(item, scope))
            .collect::<Result<Vec<_>, Error>>()
            .map(Value::Array),
        Expr::Path(path) => evaluate_path(path, scope),
        Expr::Call { function, args } => evaluate_call(*function, args, scope),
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
        UnaryOp::Neg => negate_number(&value),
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
        BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => {
            let left = evaluate(left, scope)?;
            let right = evaluate(right, scope)?;
            evaluate_arithmetic(&left, op, &right)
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

fn evaluate_arithmetic(left: &Value, op: BinaryOp, right: &Value) -> Result<Value, Error> {
    let (Value::Number(left), Value::Number(right)) = (left, right) else {
        return Err(eval_error(format!(
            "arithmetic requires numbers, found {} and {}",
            type_name(left),
            type_name(right)
        )));
    };

    if op == BinaryOp::Div {
        let divisor = number_as_f64(right)?;
        if divisor == 0.0 {
            return Err(eval_error("division by zero"));
        }
        return finite_number(number_as_f64(left)? / divisor);
    }

    if let (Some(left), Some(right)) = (integer_i128(left), integer_i128(right)) {
        let result = match op {
            BinaryOp::Add => left.checked_add(right),
            BinaryOp::Sub => left.checked_sub(right),
            BinaryOp::Mul => left.checked_mul(right),
            BinaryOp::Rem if right == 0 => return Err(eval_error("remainder by zero")),
            BinaryOp::Rem => left.checked_rem(right),
            _ => unreachable!("arithmetic operator should be handled above"),
        }
        .ok_or_else(|| eval_error("integer arithmetic overflow"))?;
        return integer_value(result);
    }

    let left = number_as_f64(left)?;
    let right = number_as_f64(right)?;
    if op == BinaryOp::Rem && right == 0.0 {
        return Err(eval_error("remainder by zero"));
    }
    let result = match op {
        BinaryOp::Add => left + right,
        BinaryOp::Sub => left - right,
        BinaryOp::Mul => left * right,
        BinaryOp::Rem => left % right,
        _ => unreachable!("arithmetic operator should be handled above"),
    };
    finite_number(result)
}

fn negate_number(value: &Value) -> Result<Value, Error> {
    let Value::Number(number) = value else {
        return Err(eval_error(format!(
            "numeric negation requires a number, found {}",
            type_name(value)
        )));
    };

    if let Some(integer) = integer_i128(number) {
        return integer_value(
            integer
                .checked_neg()
                .ok_or_else(|| eval_error("integer negation overflow"))?,
        );
    }
    finite_number(-number_as_f64(number)?)
}

fn integer_i128(number: &Number) -> Option<i128> {
    number
        .as_i64()
        .map(i128::from)
        .or_else(|| number.as_u64().map(i128::from))
}

fn integer_value(value: i128) -> Result<Value, Error> {
    if value.is_negative() {
        i64::try_from(value)
            .map(Number::from)
            .map(Value::Number)
            .map_err(|_| eval_error("integer result is outside JSON range"))
    } else {
        u64::try_from(value)
            .map(Number::from)
            .map(Value::Number)
            .map_err(|_| eval_error("integer result is outside JSON range"))
    }
}

fn finite_number(value: f64) -> Result<Value, Error> {
    Number::from_f64(value)
        .map(Value::Number)
        .ok_or_else(|| eval_error("floating-point result is not finite"))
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

fn evaluate_call(function: Builtin, args: &[Expr], scope: &Scope) -> Result<Value, Error> {
    let args = args
        .iter()
        .map(|arg| evaluate(arg, scope))
        .collect::<Result<Vec<_>, Error>>()?;

    let name = function.name();
    require_arity(name, &args, function.arity())?;
    match function {
        Builtin::StringContains => string_binary(name, &args, |value, part| value.contains(part)),
        Builtin::StringStartsWith => {
            string_binary(name, &args, |value, prefix| value.starts_with(prefix))
        }
        Builtin::StringEndsWith => {
            string_binary(name, &args, |value, suffix| value.ends_with(suffix))
        }
        Builtin::StringLength => {
            string_map(name, &args, |value| count_value(value.chars().count()))
        }
        Builtin::StringLower => {
            string_map(name, &args, |value| Ok(Value::String(value.to_lowercase())))
        }
        Builtin::StringUpper => {
            string_map(name, &args, |value| Ok(Value::String(value.to_uppercase())))
        }
        Builtin::StringTrim => string_map(name, &args, |value| {
            Ok(Value::String(value.trim().to_owned()))
        }),
        Builtin::ListContains => Ok(Value::Bool(contains(&args[0], &args[1])?)),
        Builtin::ListLength => {
            let Value::Array(values) = &args[0] else {
                return Err(function_type_error(name, "array", &args[0]));
            };
            count_value(values.len())
        }
        Builtin::DateBefore => date_binary(name, &args, std::cmp::Ordering::is_lt),
        Builtin::DateAfter => date_binary(name, &args, std::cmp::Ordering::is_gt),
        Builtin::DateBetween => date_between(name, &args),
    }
}

fn string_binary(
    name: &str,
    args: &[Value],
    apply: impl FnOnce(&str, &str) -> bool,
) -> Result<Value, Error> {
    let left = function_string(name, &args[0])?;
    let right = function_string(name, &args[1])?;
    Ok(Value::Bool(apply(left, right)))
}

fn string_map(
    name: &str,
    args: &[Value],
    apply: impl FnOnce(&str) -> Result<Value, Error>,
) -> Result<Value, Error> {
    apply(function_string(name, &args[0])?)
}

fn date_binary(
    name: &str,
    args: &[Value],
    check: impl FnOnce(std::cmp::Ordering) -> bool,
) -> Result<Value, Error> {
    let left = function_date(name, &args[0])?;
    let right = function_date(name, &args[1])?;
    Ok(Value::Bool(check(left.cmp(&right))))
}

fn date_between(name: &str, args: &[Value]) -> Result<Value, Error> {
    let value = function_date(name, &args[0])?;
    let start = function_date(name, &args[1])?;
    let end = function_date(name, &args[2])?;
    Ok(Value::Bool(start <= value && value <= end))
}

fn function_date(name: &str, value: &Value) -> Result<DateTime<chrono::FixedOffset>, Error> {
    let value = function_string(name, value)?;
    DateTime::parse_from_rfc3339(value)
        .map_err(|_| eval_error(format!("function `{name}` requires RFC 3339 timestamps")))
}

fn function_string<'a>(name: &str, value: &'a Value) -> Result<&'a str, Error> {
    value
        .as_str()
        .ok_or_else(|| function_type_error(name, "string", value))
}

fn require_arity(name: &str, args: &[Value], expected: usize) -> Result<(), Error> {
    if args.len() == expected {
        Ok(())
    } else {
        Err(eval_error(format!(
            "function `{name}` expects {expected} arguments, got {}",
            args.len()
        )))
    }
}

fn function_type_error(name: &str, expected: &str, value: &Value) -> Error {
    eval_error(format!(
        "function `{name}` expects {expected}, found {}",
        type_name(value)
    ))
}

fn count_value(value: usize) -> Result<Value, Error> {
    u64::try_from(value)
        .map(Number::from)
        .map(Value::Number)
        .map_err(|_| eval_error("collection length exceeds JSON integer range"))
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
    Error::new(ErrorCode::ExpressionEvaluation, message)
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
