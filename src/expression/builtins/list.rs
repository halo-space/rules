use serde_json::Value;

use super::{count, type_error};
use crate::Error;
use crate::expression::{equality, operand::Operand};

pub(super) fn length(name: &str, value: &Operand<'_, '_>) -> Result<Value, Error> {
    match value {
        Operand::Array { items, .. } => count(items.len()),
        other => count(list(name, other)?.len()),
    }
}

pub(super) fn contains(name: &str, args: Vec<Operand<'_, '_>>) -> Result<Value, Error> {
    let [values, needle] = args
        .try_into()
        .unwrap_or_else(|_| unreachable!("arity checked before dispatch"));
    let needle = needle.resolve();
    if let Operand::Array { items, .. } = values {
        for item in items {
            if equality::equal(&item.resolve(), &needle)? {
                return Ok(Value::Bool(true));
            }
        }
        return Ok(Value::Bool(false));
    }
    Ok(Value::Bool(equality::contains(
        list(name, &values)?,
        &needle,
    )?))
}

fn list<'a>(name: &str, value: &'a Operand<'a, 'a>) -> Result<&'a [Value], Error> {
    match value {
        Operand::Input(Value::Array(items))
        | Operand::Local(Value::Array(items))
        | Operand::Owned(Value::Array(items)) => Ok(items),
        _ => Err(type_error(name, "array", value)),
    }
}
