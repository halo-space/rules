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
    /// Deterministic counters collected during this execution.
    pub stats: ExecutionStats,
}

/// Deterministic counters collected during one rule execution.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionStats {
    /// Number of enabled rules considered by the matcher.
    pub rules_considered: usize,
    /// Number of patterns in the considered rules.
    pub patterns_considered: usize,
    /// Number of candidate facts evaluated by the matcher.
    pub candidate_visits: usize,
    /// Number of intermediate bindings materialized.
    pub bindings_produced: usize,
    /// Number of hits produced before hit policy filtering.
    pub hits_produced: usize,
    /// Number of hits selected by hit policy.
    pub selected_hits: usize,
    /// Number of actions completed successfully.
    pub actions_executed: usize,
    /// Number of events produced.
    pub events_produced: usize,
    /// Number of invocations produced.
    pub invocations_produced: usize,
    /// Number of fact updates recorded.
    pub updated_facts: usize,
}

impl Decision {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_parts(
        id: String,
        version: Option<String>,
        matched: Vec<Matched>,
        events: Vec<Event>,
        updated_facts: Vec<UpdatedFact>,
        invocations: Vec<Invocation>,
        facts: Vec<Fact>,
        stats: ExecutionStats,
    ) -> Self {
        Self {
            id,
            version,
            matched,
            events,
            updated_facts,
            invocations,
            facts,
            stats,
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
