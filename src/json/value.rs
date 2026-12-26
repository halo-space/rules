use serde_json::Value;

use crate::Error;
use crate::error::{Code, Phase};
use crate::size::Budget;

use super::depth;

pub(super) fn prepare(mut value: Value, mut budget: Budget) -> Result<Value, Error> {
    if depth::check(&value, 0, depth::MAX, "definition depth").is_err() {
        depth::discard([value]);
        return Err(
            Error::new(Code::InvalidJson, "definition nesting limit exceeded")
                .at(Phase::Compile, "$"),
        );
    }
    budget.charge(&value)?;
    value.sort_all_objects();
    Ok(value)
}
