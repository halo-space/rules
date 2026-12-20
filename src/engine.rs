mod batch;
mod build;
mod execute;

use std::sync::Arc;

use crate::limits::Limits;
use crate::model::Plan;

#[derive(Debug, Clone)]
pub struct Engine {
    plan: Arc<Plan>,
    limits: Limits,
}

impl Engine {
    /// Returns the immutable limits used by this engine.
    #[must_use]
    pub const fn limits(&self) -> Limits {
        self.limits
    }

    /// Lists static dependencies without evaluating expressions or reading facts.
    #[must_use]
    pub fn inspect(&self) -> crate::inspect::Plan<'_> {
        crate::inspect::plan(&self.plan)
    }
}
