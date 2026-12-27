/// Limits for one execution, including each independent batch item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Run {
    /// Host function calls in this phase.
    pub max_calls: usize,
    /// Cumulative compact JSON bytes returned by host functions in this phase.
    pub max_call_bytes: usize,
    /// Compact JSON bytes in one argument array, including punctuation.
    pub max_args_bytes: usize,
    /// Compact bytes of owned operands waiting for later expressions.
    /// Per evaluation stack. Borrowed leaves cost zero. Set a finite limit
    /// to opt in. The default `usize::MAX` disables this extra check.
    pub max_pending_bytes: usize,
    /// Maximum compact JSON bytes in one runtime expression value.
    pub max_value_bytes: usize,
    /// Combined compact JSON bytes owned by lazy variables in one candidate
    /// or action. Borrowed inputs cost zero. Aliases share their source.
    /// Defaults to 32 MiB, independent of the per-value limit.
    pub max_vars_bytes: usize,
    /// Maximum container depth of a runtime value, including host results.
    /// JSON values are always bounded to 127 containers. Fact admission is independent.
    pub max_value_depth: usize,
    /// Maximum compact JSON bytes in the entire input array, including IDs and types.
    pub max_input_bytes: usize,
    /// Maximum Facts accepted by one execution.
    pub max_facts: usize,
    /// Maximum candidate visits across index construction and matching in one run.
    pub max_visits: usize,
    /// Maximum partial bindings materialized after one Pattern.
    pub max_bindings: usize,
    /// Maximum sum of pattern output rows across all rules, before policy selection.
    /// Counts the same rows as [`crate::Stats::bindings`]. Defaults to 1,000,000.
    pub max_total_bindings: usize,
    /// Maximum aggregate hits materialized before hit policy runs.
    pub max_hits: usize,
    /// Maximum bytes in one input Fact data value.
    pub max_fact_bytes: usize,
    /// Maximum events per execution, checked before rendering the payload.
    pub max_events: usize,
    /// Maximum commands per execution, checked before rendering arguments.
    pub max_commands: usize,
    /// Maximum updates per execution, checked before evaluating the assignment.
    pub max_updates: usize,
    /// Maximum serialized bytes in the returned Decision.
    pub max_decision_bytes: usize,
}

impl Default for Run {
    fn default() -> Self {
        Self {
            max_calls: super::MAX_CALLS,
            max_call_bytes: super::MAX_CALL_BYTES,
            max_args_bytes: super::MAX_ARGS_BYTES,
            max_pending_bytes: usize::MAX,
            max_value_bytes: 8 * 1024 * 1024,
            max_vars_bytes: 32 * 1024 * 1024,
            max_value_depth: 64,
            max_input_bytes: 32 * 1024 * 1024,
            max_facts: 1_000_000,
            max_visits: 10_000_000,
            max_bindings: 100_000,
            max_total_bindings: 1_000_000,
            max_hits: 100_000,
            max_fact_bytes: 4 * 1024 * 1024,
            max_events: 100_000,
            max_commands: 100_000,
            max_updates: 100_000,
            max_decision_bytes: 32 * 1024 * 1024,
        }
    }
}
