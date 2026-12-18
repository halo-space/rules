//! Fact data and conversion of caller inputs.

use serde::{Deserialize, Serialize};
use serde_json::Value;

mod input;

pub use input::Input;

/// A typed business fact with an identity and JSON data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    #[serde(rename = "type")]
    pub fact_type: String,
    pub id: String,
    pub data: Value,
}

impl Fact {
    #[must_use]
    pub fn new(
        fact_type: impl Into<String>,
        id: impl Into<String>,
        data: impl Into<Value>,
    ) -> Self {
        Self {
            fact_type: fact_type.into(),
            id: id.into(),
            data: data.into(),
        }
    }
}
