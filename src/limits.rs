use crate::error::{Code, Error, Phase};

/// Resource boundaries applied while compiling and executing rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Maximum UTF-8 bytes in one Rule IR document.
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
    /// Maximum parser nesting, AST depth and computed payload container depth.
    pub max_expression_depth: usize,
    /// Maximum AST nodes in one expression.
    pub max_expression_nodes: usize,
    /// Maximum custom calls per compilation and separately per execution.
    pub max_calls: usize,
    /// Maximum cumulative compact JSON bytes returned by custom functions per phase.
    pub max_call_bytes: usize,
    /// Maximum compact JSON bytes in one argument array, including punctuation.
    pub max_args_bytes: usize,
    /// Maximum compact JSON bytes in one runtime expression value.
    pub max_value_bytes: usize,
    /// Maximum number of nested containers in one runtime expression value.
    pub max_value_depth: usize,
    /// Maximum compact JSON bytes in the entire input array, including IDs and types.
    pub max_input_bytes: usize,
    /// Maximum Facts accepted by one execution.
    pub max_facts: usize,
    /// Maximum matcher candidate visits across one execution.
    pub max_visits: usize,
    /// Maximum partial bindings materialized after one Pattern.
    pub max_bindings: usize,
    /// Maximum aggregate hits materialized before hit policy runs.
    pub max_hits: usize,
    /// Maximum bytes in one input Fact data value.
    pub max_fact_bytes: usize,
    /// Maximum events produced by one execution.
    pub max_events: usize,
    /// Maximum commands produced by one execution.
    pub max_commands: usize,
    /// Maximum updates recorded by one execution.
    pub max_updates: usize,
    /// Maximum serialized bytes in the returned Decision.
    pub max_decision_bytes: usize,
}

impl Default for Limits {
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
            max_calls: 100_000,
            max_call_bytes: 4 * 1024 * 1024,
            max_args_bytes: 8 * 1024 * 1024,
            max_value_bytes: 8 * 1024 * 1024,
            max_value_depth: 64,
            max_input_bytes: 32 * 1024 * 1024,
            max_facts: 1_000_000,
            max_visits: 10_000_000,
            max_bindings: 100_000,
            max_hits: 100_000,
            max_fact_bytes: 4 * 1024 * 1024,
            max_events: 100_000,
            max_commands: 100_000,
            max_updates: 100_000,
            max_decision_bytes: 32 * 1024 * 1024,
        }
    }
}

pub(crate) fn resource_limit_error(resource: &str, maximum: usize, attempted: usize) -> Error {
    Error::new(
        Code::ResourceLimitExceeded,
        format!("{resource} limit exceeded: maximum {maximum}, attempted {attempted}"),
    )
    .with_location(Phase::Limit, resource)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CompileLimits {
    pub(crate) rule_bytes: usize,
    pub(crate) rules: usize,
    pub(crate) patterns: usize,
    pub(crate) actions: usize,
    pub(crate) payloads: usize,
    payload_bytes: usize,
    args_bytes: usize,
    pub(crate) vars: usize,
    bytes: usize,
    tokens: usize,
    depth: usize,
    nodes: usize,
}

impl Limits {
    pub(crate) const fn compilation(self) -> CompileLimits {
        CompileLimits {
            rule_bytes: self.max_rule_bytes,
            rules: self.max_rules,
            patterns: self.max_patterns,
            actions: self.max_actions,
            payloads: self.max_payloads,
            payload_bytes: self.max_payload_bytes,
            args_bytes: self.max_args_bytes,
            vars: self.max_vars,
            bytes: self.max_expression_bytes,
            tokens: self.max_expression_tokens,
            depth: self.max_expression_depth,
            nodes: self.max_expression_nodes,
        }
    }
}
