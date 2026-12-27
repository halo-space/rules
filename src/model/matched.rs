use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Matched {
    pub rule_id: String,
    /// Names are unique within this record and serialize in sorted order.
    #[serde(deserialize_with = "super::bindings::read")]
    pub bindings: BTreeMap<String, FactRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactRef {
    #[serde(rename = "type")]
    pub fact_type: String,
    pub id: String,
}
