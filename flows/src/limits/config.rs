use super::{Compile, Run};

/// Resource settings for construction and execution.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Limits {
    /// Checked while building the plan.
    pub compile: Compile,
    /// Retained for input checks and execution.
    pub run: Run,
}
