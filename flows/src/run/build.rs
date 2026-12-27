use std::sync::Arc;

use rules::json::Source;

use crate::{Error, Limits, Registry, Runner, compile};

impl Runner {
    /// Builds a reusable runner from text or an owned JSON value with default limits.
    ///
    /// Both build methods validate the graph, joins and explicit exits before
    /// resolving all component kinds. Invalid, repeated or connected exit labels
    /// stop construction before any factory runs. Factories run in node order.
    /// Each component's routes are checked before building the next node.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid JSON, graph, configuration or routes,
    /// missing registrations, or exceeded limits.
    pub fn build<'a>(input: impl Into<Source<'a>>, registry: &Registry) -> Result<Self, Error> {
        Self::build_with(input, registry, Limits::default())
    }

    /// Checks the graph with `limits.compile` and retains `limits.run` for the runner.
    /// Follows the same factory order as [`Self::build`].
    ///
    /// # Errors
    ///
    /// Returns an error for invalid JSON, graph, configuration or routes,
    /// missing registrations, or exceeded limits.
    pub fn build_with<'a>(
        input: impl Into<Source<'a>>,
        registry: &Registry,
        limits: Limits,
    ) -> Result<Self, Error> {
        let plan = compile::from_source(input.into(), registry, limits)?;
        Ok(Self {
            plan: Arc::new(plan),
        })
    }
}
