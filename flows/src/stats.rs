use serde::{Deserialize, Serialize};

/// Deterministic counters collected during one Flow run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    /// Number of component executions.
    pub steps: usize,
    /// Number of route emissions produced by components.
    pub emits: usize,
    /// Number of terminal branch completions.
    pub completions: usize,
}
