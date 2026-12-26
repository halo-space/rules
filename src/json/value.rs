use serde_json::Value;

use crate::Error;
use crate::error::{Code, Phase};
use crate::size::{Budget, check_depth};

// Match serde_json's default limit, which rejects the 128th container.
const MAX_DEPTH: usize = 127;

pub(super) fn prepare(mut value: Value, mut budget: Budget) -> Result<Value, Error> {
    if check_depth(&value, 0, MAX_DEPTH, "definition depth").is_err() {
        discard(value);
        return Err(
            Error::new(Code::InvalidJson, "definition nesting limit exceeded")
                .at(Phase::Compile, "$"),
        );
    }
    budget.charge(&value)?;
    value.sort_all_objects();
    Ok(value)
}

// An externally constructed value can be too deep even for recursive drop.
fn discard(value: Value) {
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        match value {
            Value::Array(items) => pending.extend(items),
            Value::Object(items) => pending.extend(items.into_values()),
            _ => {}
        }
    }
}
