use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Error;

mod depth;
mod size;

/// A payload and its transport metadata.
///
/// Construction preserves the supplied values. [`Runner::check`](crate::Runner::check)
/// and execution allow up to 127 nested arrays or objects in the payload and
/// in each metadata value separately. Dropping an unchecked message is safe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    payload: Value,
    metadata: BTreeMap<String, Value>,
}

impl Message {
    #[must_use]
    pub fn new(payload: impl Into<Value>) -> Self {
        Self {
            payload: payload.into(),
            metadata: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn with_metadata(payload: impl Into<Value>, metadata: BTreeMap<String, Value>) -> Self {
        Self {
            payload: payload.into(),
            metadata,
        }
    }

    #[must_use]
    pub const fn payload(&self) -> &Value {
        &self.payload
    }

    #[must_use]
    pub const fn metadata(&self) -> &BTreeMap<String, Value> {
        &self.metadata
    }

    /// Transfers both original parts, including any unchecked values.
    /// The caller is responsible for handling and dropping the raw JSON.
    #[must_use]
    pub fn into_parts(mut self) -> (Value, BTreeMap<String, Value>) {
        (self.payload.take(), std::mem::take(&mut self.metadata))
    }

    pub(crate) fn size(&self, maximum: usize) -> Result<usize, Error> {
        depth::check(&self.payload, "message depth")?;
        for value in self.metadata.values() {
            depth::check(value, "metadata depth")?;
        }
        size::measure(self, maximum)
    }
}

impl Drop for Message {
    fn drop(&mut self) {
        // Cancellation and early errors can bypass admission entirely.
        depth::discard(&mut self.payload);
        for value in self.metadata.values_mut() {
            depth::discard(value);
        }
    }
}
