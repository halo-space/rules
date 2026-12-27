/// Limits for one rule definition and its static expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Compile {
    /// Maximum bytes of both the original rule text and its compact JSON encoding.
    pub max_rule_bytes: usize,
    /// Maximum rules in one Rule IR document.
    pub max_rules: usize,
    /// Maximum patterns across all rules.
    pub max_patterns: usize,
    /// Maximum actions across all rules.
    pub max_actions: usize,
    /// Maximum payload declarations in one Rule IR document.
    pub max_payloads: usize,
    /// Maximum combined compact JSON bytes of the prepared payload values.
    pub max_payload_bytes: usize,
    /// Maximum vars declared in one rule.
    pub max_vars: usize,
    /// Maximum UTF-8 bytes in one expression source.
    pub max_expression_bytes: usize,
    /// Maximum non-EOF tokens in one expression.
    pub max_expression_tokens: usize,
    /// Maximum parser nesting, AST depth and computed value depth, including host results.
    /// Nesting and tree depth are each capped at 127, even when configured higher.
    /// JSON values have their own ceiling of 127 containers.
    pub max_expression_depth: usize,
    /// Maximum AST nodes in one expression.
    pub max_expression_nodes: usize,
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
}

impl Default for Compile {
    fn default() -> Self {
        Self {
            max_rule_bytes: 4 * 1024 * 1024,
            max_rules: 100_000,
            max_patterns: 500_000,
            max_actions: 500_000,
            max_payloads: 100_000,
            max_payload_bytes: 4 * 1024 * 1024,
            max_vars: 1_024,
            max_expression_bytes: 16 * 1024,
            max_expression_tokens: 4_096,
            max_expression_depth: 64,
            max_expression_nodes: 4_096,
            max_calls: super::MAX_CALLS,
            max_call_bytes: super::MAX_CALL_BYTES,
            max_args_bytes: super::MAX_ARGS_BYTES,
            max_pending_bytes: usize::MAX,
        }
    }
}
