use std::fmt;

use crate::Error;

/// A failed execution contains diagnostics only, never a partial decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub error: Box<Error>,
    pub steps: Vec<Step>,
}

/// A reached pattern, with zero-based source indexes including disabled rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct Step {
    pub rule: usize,
    pub pattern: usize,
    pub candidates: usize,
    /// None when the stage failed before producing a complete count.
    pub bindings: Option<usize>,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(f)
    }
}

impl std::error::Error for Failure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.error.as_ref())
    }
}
