use serde_json::Value;

use crate::{Error, error::Code};

// Serde also accepts positional arrays for structs. Component configuration
// stays opaque until its factory interprets it.
pub(super) fn check(value: &Value) -> Result<(), Error> {
    let expected = || Error::new(Code::InvalidJson, "expected a JSON object");
    if !value.is_object() {
        return Err(expected().at("$"));
    }
    for field in ["nodes", "edges"] {
        if let Some(items) = value[field].as_array()
            && let Some(index) = items.iter().position(|item| !item.is_object())
        {
            return Err(expected().at(format!("{field}[{index}]")));
        }
    }
    Ok(())
}
