mod batch;
mod build;
mod execute;

pub use execute::{evaluate, evaluate_with_limits};

use std::sync::Arc;

use crate::limits::Limits;
use crate::model::Plan;

#[derive(Debug, Clone)]
pub struct Engine {
    plan: Arc<Plan>,
    limits: Limits,
}

impl Engine {
    /// Lists static dependencies without evaluating expressions or reading facts.
    #[must_use]
    pub fn inspect(&self) -> crate::inspect::Plan<'_> {
        crate::inspect::plan(&self.plan)
    }
}
