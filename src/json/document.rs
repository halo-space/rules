use serde_json::Value;

use crate::Error;
use crate::error::{Code, Phase};
use crate::size::Budget;

use super::depth;

/// A depth-checked definition awaiting compact byte admission.
pub(crate) struct Document {
    value: Value,
    budget: Budget,
}

impl Document {
    pub(crate) fn new(value: Value, budget: Budget) -> Result<Self, Error> {
        if depth::check(&value, 0, depth::MAX, "definition depth").is_err() {
            depth::discard([value]);
            return Err(
                Error::new(Code::InvalidJson, "definition nesting limit exceeded")
                    .at(Phase::Compile, "$"),
            );
        }
        Ok(Self { value, budget })
    }

    pub(crate) fn normalize(mut self) -> Result<Value, Error> {
        self.budget.charge(&self.value)?;
        self.value.sort_all_objects();
        Ok(self.value)
    }

    /// Emit canonical bytes while preserving the first excessive write in input order.
    pub(crate) fn encode(self, sink: impl FnMut(&[u8])) -> Result<(Value, usize), Error> {
        let mut budget = self.budget;
        let value = if ordered(&self.value) {
            self.value
        } else {
            // With insertion-ordered maps, sorting before admission can change the error.
            self.normalize()?
        };
        budget.encode(&value, sink)?;
        Ok((value, budget.used()))
    }
}

fn ordered(value: &Value) -> bool {
    match value {
        Value::Object(fields) => fields.keys().is_sorted() && fields.values().all(ordered),
        Value::Array(values) => values.iter().all(ordered),
        _ => true,
    }
}
