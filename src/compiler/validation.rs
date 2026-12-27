use serde_json::{Map, Value};

use crate::Error;
use crate::error::Code;

/// Missing action fields and an empty object have identical semantics.
pub(super) fn object(
    value: Option<Value>,
    name: &str,
    rule_id: &str,
) -> Result<Map<String, Value>, Error> {
    match value {
        None => Ok(Map::new()),
        Some(Value::Object(fields)) => Ok(fields),
        Some(_) => Err(schema(format!("{name} must be an object"), rule_id)),
    }
}

pub(super) fn name(value: &str, name: &str, rule_id: &str) -> Result<(), Error> {
    if value.trim().is_empty() {
        return Err(schema(format!("{name} name is empty"), rule_id));
    }
    Ok(())
}

pub(super) fn schema(message: impl Into<String>, rule_id: &str) -> Error {
    Error::new(Code::InvalidSchema, message).with_rule_id(rule_id.to_owned())
}
