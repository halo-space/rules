use rules::Fact;
use serde_json::Value;

use crate::Error;
use crate::error::{Code, path};

/// Move the named fields out of each record. The engine owns identity and
/// data validation, so its failures keep the typed rule cause.
pub(super) fn decode(payload: Value) -> Result<Vec<Fact>, Error> {
    let Value::Array(items) = payload else {
        return Err(Error::new(
            Code::InvalidMessage,
            "decision payload must be a Fact array",
        )
        .at("payload"));
    };
    items
        .into_iter()
        .enumerate()
        .map(|(index, item)| fact(index, item))
        .collect()
}

fn fact(index: usize, item: Value) -> Result<Fact, Error> {
    let Value::Object(mut fields) = item else {
        return Err(Error::new(Code::InvalidMessage, "expected a Fact object")
            .at(format!("payload[{index}]")));
    };
    let mut text = |name: &str| match fields.remove(name) {
        Some(Value::String(value)) => Ok(value),
        Some(_) => Err(invalid(index, name, "expected a string")),
        None => Err(invalid(index, name, "missing Fact field")),
    };
    let fact_type = text("type")?;
    let id = text("id")?;
    let data = fields
        .remove("data")
        .ok_or_else(|| invalid(index, "data", "missing Fact field"))?;
    // Map iteration order depends on serde_json's preserve_order feature.
    if let Some(name) = fields.keys().min() {
        return Err(invalid(index, name, "unexpected Fact field"));
    }
    Ok(Fact::new(fact_type, id, data))
}

fn invalid(index: usize, name: &str, message: &str) -> Error {
    let mut path = format!("payload[{index}]");
    path::field(&mut path, name);
    Error::new(Code::InvalidMessage, message).at(path)
}
