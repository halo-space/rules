mod batch;
mod execute;

use std::sync::Arc;

use crate::json::Source;
use crate::limits::Run;
use crate::model::Plan;
use crate::{Compiler, Error};

/// Executes an immutable plan with independent state for every input.
#[derive(Debug, Clone)]
pub struct Engine {
    plan: Arc<Plan>,
    limits: Run,
}

impl Engine {
    /// Builds with default limits and built-in functions, without a cache.
    /// Use [`Compiler`] for validation, limits, caching or host functions.
    ///
    /// # Errors
    ///
    /// Returns the first definition or compilation error.
    pub fn build<'a>(input: impl Into<Source<'a>>) -> Result<Self, Error> {
        Compiler::new().compile(input)
    }

    pub(crate) fn from_plan(plan: Arc<Plan>, limits: Run) -> Self {
        Self { plan, limits }
    }

    /// Returns the limits applied to each input and execution.
    #[must_use]
    pub const fn limits(&self) -> Run {
        self.limits
    }

    /// Lists static dependencies without evaluating expressions or reading facts.
    #[must_use]
    pub fn inspect(&self) -> crate::inspect::Plan<'_> {
        crate::inspect::plan(&self.plan)
    }
}
