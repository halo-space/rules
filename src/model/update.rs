use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One field written by an `assign` action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    pub fact_type: String,
    pub id: String,
    pub path: String,
    #[serde(deserialize_with = "crate::json::field")]
    pub value: Value,
}
