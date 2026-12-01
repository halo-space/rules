use crate::error::{Error, ErrorCode, ErrorPhase};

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
    /// Maximum vars declared in one rule.
    pub max_vars: usize,
    /// Maximum UTF-8 bytes in one expression source.
    pub max_expression_bytes: usize,
    /// Maximum non-EOF tokens in one expression.
    pub max_expression_tokens: usize,
    /// Maximum parser nesting and resulting AST depth for one expression.
    pub max_expression_depth: usize,
    /// Maximum AST nodes in one expression.
    pub max_expression_nodes: usize,
    /// Maximum Facts accepted by one execution.
    pub max_facts: usize,
    /// Maximum matcher candidate visits across one execution.
    pub max_candidate_visits: usize,
    /// Maximum partial bindings materialized after one Pattern.
    pub max_bindings: usize,
    /// Maximum aggregate hits materialized before hit policy runs.
    pub max_hits: usize,
    /// Maximum live candidate evaluation records in the incremental matcher.
    pub max_evaluations: usize,
    /// Maximum live quantified frontier records in the incremental matcher.
    pub max_frontiers: usize,
    /// Maximum live reverse-dependency links in the incremental matcher.
    pub max_dependencies: usize,
    /// Maximum bytes in one input Fact data value.
    pub max_fact_bytes: usize,
    /// Maximum events produced by one execution.
    pub max_events: usize,
    /// Maximum invocations produced by one execution.
    pub max_invocations: usize,
    /// Maximum updated facts recorded by one execution.
    pub max_updated_facts: usize,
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
            max_vars: 1_024,
            max_expression_bytes: 16 * 1024,
            max_expression_tokens: 4_096,
            max_expression_depth: 64,
            max_expression_nodes: 4_096,
            max_facts: 1_000_000,
            max_candidate_visits: 10_000_000,
            max_bindings: 100_000,
            max_hits: 100_000,
            max_evaluations: 1_000_000,
            max_frontiers: 100_000,
            max_dependencies: 4_000_000,
            max_fact_bytes: 4 * 1024 * 1024,
            max_events: 100_000,
            max_invocations: 100_000,
            max_updated_facts: 100_000,
            max_decision_bytes: 32 * 1024 * 1024,
        }
    }
}

pub(crate) fn resource_limit_error(resource: &str, maximum: usize, attempted: usize) -> Error {
    Error::new(
        ErrorCode::ResourceLimitExceeded,
        format!("{resource} limit exceeded: maximum {maximum}, attempted {attempted}"),
    )
    .with_location(ErrorPhase::Limit, resource)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CompilationLimits {
    pub(crate) rule_bytes: usize,
    pub(crate) rules: usize,
    pub(crate) patterns: usize,
    pub(crate) actions: usize,
    pub(crate) payloads: usize,
    pub(crate) vars: usize,
    bytes: usize,
    tokens: usize,
    depth: usize,
    nodes: usize,
}

impl Limits {
    pub(crate) const fn compilation(self) -> CompilationLimits {
        CompilationLimits {
            rule_bytes: self.max_rule_bytes,
            rules: self.max_rules,
            patterns: self.max_patterns,
            actions: self.max_actions,
            payloads: self.max_payloads,
            vars: self.max_vars,
            bytes: self.max_expression_bytes,
            tokens: self.max_expression_tokens,
            depth: self.max_expression_depth,
            nodes: self.max_expression_nodes,
        }
    }
}
