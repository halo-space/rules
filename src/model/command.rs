use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::FactRef;

/// A rendered `invoke` action awaiting dispatch by the host.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Command {
    pub name: String,
    #[serde(deserialize_with = "crate::json::field")]
    pub args: Value,
    pub rule_id: String,
    /// Names are unique within this record and serialize in sorted order.
    #[serde(deserialize_with = "super::bindings::read")]
    pub bindings: BTreeMap<String, FactRef>,
}
