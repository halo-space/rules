use serde::{Deserialize, Serialize};

/// Deterministic counters collected during one rule execution.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    /// Number of enabled rules considered by the matcher.
    pub rules: usize,
    /// Number of patterns in the considered rules.
    pub patterns: usize,
    /// Number of candidate facts evaluated by the matcher.
    pub visits: usize,
    /// Sum of each reached pattern's output, including retained quantified bindings.
    pub bindings: usize,
    /// Number of hits produced before hit policy filtering.
    pub hits: usize,
    /// Number of hits selected by hit policy.
    pub selected_hits: usize,
    /// Number of actions completed successfully.
    pub actions: usize,
    /// Number of events produced.
    pub events: usize,
    /// Number of commands produced.
    pub commands: usize,
    /// Number of fact updates recorded.
    pub updates: usize,
}
