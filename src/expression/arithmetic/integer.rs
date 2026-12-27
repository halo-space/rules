use serde_json::{Number, Value};

use super::{BinaryOp, Error, eval_error};

pub(super) fn evaluate(left: i128, op: BinaryOp, right: i128) -> Result<Value, Error> {
    let result = match op {
        BinaryOp::Add => left.checked_add(right),
        BinaryOp::Sub => left.checked_sub(right),
        BinaryOp::Mul => left.checked_mul(right),
        BinaryOp::Rem if right == 0 => return Err(eval_error("remainder by zero")),
        // The remainder is zero even when MIN / -1 would overflow.
        BinaryOp::Rem if right == -1 => Some(0),
        BinaryOp::Rem => left.checked_rem(right),
        _ => unreachable!("only integer operators reach this branch"),
    }
    .ok_or_else(|| eval_error("integer arithmetic overflow"))?;

    // Enabling arbitrary_precision in the host must not change the overflow
    // boundary of an operation on two ordinary JSON integers.
    if !ordinary(result) && ordinary(left) && ordinary(right) {
        return Err(eval_error("integer result is outside JSON range"));
    }
    Number::from_i128(result)
        .map(Value::Number)
        .ok_or_else(|| eval_error("integer result is outside JSON range"))
}

fn ordinary(n: i128) -> bool {
    (i128::from(i64::MIN)..=i128::from(u64::MAX)).contains(&n)
}

pub(super) fn float(n: i128) -> Result<f64, Error> {
    // Only bits between the highest and lowest set bit occupy the significand.
    let magnitude = n.unsigned_abs();
    if magnitude.bit_width() > f64::MANTISSA_DIGITS + magnitude.trailing_zeros() {
        return Err(eval_error("integer cannot be represented exactly as f64"));
    }
    #[allow(clippy::cast_precision_loss)]
    Ok(n as f64)
}
