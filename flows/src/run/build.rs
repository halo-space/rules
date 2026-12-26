use std::sync::Arc;

use rules::json::Source;

use crate::{Error, Limits, Registry, Runner, compile};

impl Runner {
    /// Builds a reusable runner from text or an owned JSON value with default limits.
    ///
    /// # Errors
    ///
    /// Returns an error for oversized or duplicate-key JSON, invalid graph
    /// structure, component configuration, or resource usage.
    pub fn build(input: impl Into<Source>, registry: &Registry) -> Result<Self, Error> {
        Self::build_with(input, registry, Limits::default())
    }

    /// Checks the graph with `limits.compile` and retains `limits.run` for the runner.
    ///
    /// # Errors
    ///
    /// Returns an error for oversized or duplicate-key JSON, invalid graph
    /// structure, component configuration, or resource usage.
    pub fn build_with(
        input: impl Into<Source>,
        registry: &Registry,
        limits: Limits,
    ) -> Result<Self, Error> {
        let plan = compile::from_source(input.into(), registry, limits)?;
        Ok(Self {
            plan: Arc::new(plan),
        })
    }
}
