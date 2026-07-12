use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Fact;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Decision {
    pub id: String,
    pub version: Option<String>,
    pub matched: Vec<Matched>,
    pub events: Vec<Event>,
    pub updated_facts: Vec<UpdatedFact>,
    pub invocations: Vec<Invocation>,
    pub facts: Vec<Fact>,
}

impl Decision {
    pub(crate) fn from_parts(
        id: String,
        version: Option<String>,
        matched: Vec<Matched>,
        events: Vec<Event>,
        updated_facts: Vec<UpdatedFact>,
        invocations: Vec<Invocation>,
        facts: Vec<Fact>,
    ) -> Self {
        Self {
            id,
            version,
            matched,
            events,
            updated_facts,
            invocations,
            facts,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Matched {
    pub rule_id: String,
    pub bindings: BTreeMap<String, FactRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactRef {
    #[serde(rename = "type")]
    pub fact_type: String,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub name: String,
    pub payload: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatedFact {
    pub fact_type: String,
    pub id: String,
    pub path: String,
    pub value: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Invocation {
    pub name: String,
    pub args: Value,
    pub rule_id: String,
    pub bindings: BTreeMap<String, FactRef>,
}
