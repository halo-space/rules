use serde::Serialize;
use serde_json::Value;

use crate::json::depth;

/// A typed business fact with an identity and JSON data.
///
/// JSON records must be objects with string `type` and `id` fields and
/// a `data` value. Use `Fact::try_from(value)` to move an owned JSON record
/// without decoding its business data again. The engine validates identities
/// and requires object data at admission.
///
/// Dropping a fact safely releases even unvalidated deep data. Use
/// [`Self::into_parts`] to move its fields out together.
#[derive(Debug, Clone, PartialEq, Serialize)]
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

    /// Moves out the fact type, ID and data without cloning.
    ///
    /// The caller is responsible for safely releasing the returned JSON value.
    #[must_use]
    pub fn into_parts(mut self) -> (String, String, Value) {
        (
            std::mem::take(&mut self.fact_type),
            std::mem::take(&mut self.id),
            self.data.take(),
        )
    }
}

impl Drop for Fact {
    fn drop(&mut self) {
        depth::release(&mut self.data);
    }
}
