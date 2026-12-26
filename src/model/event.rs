use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    /// The rule that emitted this event.
    pub rule_id: String,
    pub name: String,
    #[serde(deserialize_with = "crate::json::field")]
    pub payload: Value,
}
