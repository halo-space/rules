//! Bounded invocation history for an explicitly explained run.

use std::fmt;
use std::sync::Arc;

use crate::{Error, Output};

mod trace;
pub(crate) use trace::Trace;

/// A successful output with the actual invocations in logical step order.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub output: Output,
    pub steps: Vec<Step>,
}

/// A failed run contains no pending messages or partial completions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub error: Error,
    pub steps: Vec<Step>,
}

/// One started component invocation. Repeated calls share the node name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub node: Arc<str>,
    pub step: usize,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(f)
    }
}

impl std::error::Error for Failure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}
