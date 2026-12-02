use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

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

    #[must_use]
    pub fn into_parts(self) -> (Value, BTreeMap<String, Value>) {
        (self.payload, self.metadata)
    }
}
