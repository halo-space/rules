use serde_json::{Number, Value};

use super::ast::BinaryOp;
use super::value::{eval_error, type_name};
use crate::Error;

mod integer;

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

    if let (Some(a), Some(b)) = (left.as_i128(), right.as_i128()) {
        return integer::evaluate(a, op, b);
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

    if let Some(n) = number.as_i128() {
        return integer::evaluate(0, BinaryOp::Sub, n);
    }
    finite_number(-float(number)?)
}

fn finite_number(value: f64) -> Result<Value, Error> {
    Number::from_f64(value)
        .map(Value::Number)
        .ok_or_else(|| eval_error("floating-point result is not finite"))
}

fn float(number: &Number) -> Result<f64, Error> {
    if let Some(n) = number.as_i128() {
        return integer::float(n);
    }
    // as_f64 alone also accepts integer tokens beyond i128, rounding them.
    if !number.is_f64() {
        return Err(eval_error(
            "arithmetic requires an i128 integer or a finite float",
        ));
    }
    number
        .as_f64()
        .filter(|value| value.is_finite())
        .ok_or_else(|| eval_error("invalid floating-point number"))
}
