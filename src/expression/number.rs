const I64_MIN_F64: f64 = -9_223_372_036_854_775_808.0;
const I64_MAX_EXCLUSIVE_F64: f64 = 9_223_372_036_854_775_808.0;
const U64_MAX_EXCLUSIVE_F64: f64 = 18_446_744_073_709_551_616.0;
pub(super) fn evaluate_arithmetic(
    left: &Value,
    op: BinaryOp,
    right: &Value,
) -> Result<Value, Error> {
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

pub(super) fn negate_number(value: &Value) -> Result<Value, Error> {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum NumberKey {
    Integer(i128),
    Float(u64),
}

pub(crate) fn number_key(number: &Number) -> Option<NumberKey> {
    if let Some(integer) = integer_i128(number) {
        return Some(NumberKey::Integer(integer));
    }

    let float = number.as_f64().filter(|value| value.is_finite())?;
    if float.fract() == 0.0 && (I64_MIN_F64..U64_MAX_EXCLUSIVE_F64).contains(&float) {
        // The bounds guarantee an integral value in the JSON integer range.
        #[allow(clippy::cast_possible_truncation)]
        return Some(NumberKey::Integer(float as i128));
    }

    Some(NumberKey::Float(float.to_bits()))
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

pub(super) fn compare_numbers(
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
use serde_json::{Number, Value};

use super::ast::BinaryOp;
use super::value::{eval_error, type_name};
use crate::error::Error;
