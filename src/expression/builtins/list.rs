use serde_json::Value;

use super::{count, type_error};
use crate::Error;
use crate::expression::{equality::List, operand::Operand};

pub(super) fn length(name: &str, value: &Operand<'_, '_>) -> Result<Value, Error> {
    count(list(name, value)?.len())
}

pub(super) fn contains(
    name: &str,
    values: &Operand<'_, '_>,
    needle: &Operand<'_, '_>,
) -> Result<Value, Error> {
    list(name, values)?.contains(needle).map(Value::Bool)
}

fn list<'a>(name: &str, value: &'a Operand<'a, 'a>) -> Result<List<'a>, Error> {
    List::read(value).ok_or_else(|| type_error(name, "array", value))
}
