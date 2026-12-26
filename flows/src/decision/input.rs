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
    Fact::try_from(item).map_err(|error| {
        let mut path = format!("payload[{index}]");
        if let Some(field) = error.field() {
            path::field(&mut path, field);
        }
        Error::new(Code::InvalidMessage, error.message()).at(path)
    })
}
