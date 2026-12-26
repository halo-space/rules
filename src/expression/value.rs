use serde_json::Value;

use crate::Error;
use crate::error::Code;

pub(super) fn as_bool(value: &Value) -> Result<bool, Error> {
    value
        .as_bool()
        .ok_or_else(|| eval_error(format!("expected boolean, found {}", type_name(value))))
}

pub(super) fn eval_error(message: impl Into<String>) -> Error {
    Error::new(Code::ExpressionEvaluation, message)
}

pub(crate) fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}
