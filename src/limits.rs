use crate::error::{Error, ErrorCode};

/// Resource boundaries applied while compiling and executing rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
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
    /// Maximum live candidate evaluation records in an internal Network.
    pub max_network_evaluations: usize,
    /// Maximum live quantified frontier records in an internal Network.
    pub max_network_frontiers: usize,
    /// Maximum live reverse-dependency links in an internal Network.
    pub max_network_dependencies: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_expression_bytes: 16 * 1024,
            max_expression_tokens: 4_096,
            max_expression_depth: 64,
            max_expression_nodes: 4_096,
            max_facts: 1_000_000,
            max_candidate_visits: 10_000_000,
            max_bindings: 100_000,
            max_hits: 100_000,
            max_network_evaluations: 1_000_000,
            max_network_frontiers: 100_000,
            max_network_dependencies: 4_000_000,
        }
    }
}

pub(crate) fn resource_limit_error(resource: &str, maximum: usize, attempted: usize) -> Error {
    Error::new(
        ErrorCode::ResourceLimitExceeded,
        format!("{resource} limit exceeded: maximum {maximum}, attempted {attempted}"),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CompilationLimits {
    bytes: usize,
    tokens: usize,
    depth: usize,
    nodes: usize,
}

impl Limits {
    pub(crate) const fn compilation(self) -> CompilationLimits {
        CompilationLimits {
            bytes: self.max_expression_bytes,
            tokens: self.max_expression_tokens,
            depth: self.max_expression_depth,
            nodes: self.max_expression_nodes,
        }
    }
}
