use serde_json::{Number, Value};

use super::ast::BinaryOp;
use super::value::{eval_error, type_name};
use crate::Error;

pub(super) fn evaluate(left: &Value, op: BinaryOp, right: &Value) -> Result<Value, Error> {
    let (Value::Number(left), Value::Number(right)) = (left, right) else {
        return Err(eval_error(format!(
            "arithmetic requires numbers, found {} and {}",
            type_name(left),
            type_name(right)
        )));
    };

    if op == BinaryOp::Div {
        let divisor = float(right)?;
        if divisor == 0.0 {
            return Err(eval_error("division by zero"));
        }
        return finite_number(float(left)? / divisor);
    }

    if let (Some(left), Some(right)) = (integer(left), integer(right)) {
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

    let left = float(left)?;
    let right = float(right)?;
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

pub(super) fn negate(value: &Value) -> Result<Value, Error> {
    let Value::Number(number) = value else {
        return Err(eval_error(format!(
            "numeric negation requires a number, found {}",
            type_name(value)
        )));
    };

    if let Some(integer) = integer(number) {
        return integer_value(
            integer
                .checked_neg()
                .ok_or_else(|| eval_error("integer negation overflow"))?,
        );
    }
    finite_number(-float(number)?)
}

fn integer(number: &Number) -> Option<i128> {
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

fn float(number: &Number) -> Result<f64, Error> {
    number
        .as_f64()
        .filter(|value| value.is_finite())
        .ok_or_else(|| eval_error("invalid floating-point number"))
}
