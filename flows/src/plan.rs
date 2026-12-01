use std::collections::HashSet;
use std::fmt;
use std::sync::Arc;

use crate::{Component, Error, Limits, Registry, Route};

pub(crate) struct Node {
    pub id: String,
    pub component: Arc<dyn Component>,
    pub routes: HashSet<Route>,
}

pub(crate) struct Edge {
    pub target: usize,
    pub route: Route,
}

pub struct Plan {
    pub(crate) id: String,
    pub(crate) entry: usize,
    pub(crate) nodes: Vec<Node>,
    pub(crate) edges: Vec<Vec<Edge>>,
    pub(crate) limits: Limits,
}

impl Plan {
    /// Compiles a JSON graph with default limits.
    ///
    /// # Errors
    ///
    /// Returns an error for oversized or duplicate-key JSON, invalid graph
    /// structure, component configuration, or resource usage.
    pub fn from_json(input: impl AsRef<str>, registry: &Registry) -> Result<Self, Error> {
        Self::from_json_with_limits(input, registry, Limits::default())
    }

    /// Compiles a JSON graph with caller-controlled limits.
    ///
    /// # Errors
    ///
    /// Returns an error for oversized or duplicate-key JSON, invalid graph
    /// structure, component configuration, or resource usage.
    pub fn from_json_with_limits(
        input: impl AsRef<str>,
        registry: &Registry,
        limits: Limits,
    ) -> Result<Self, Error> {
        crate::compile::from_json(input.as_ref(), registry, limits)
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
}

impl fmt::Debug for Plan {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Plan")
            .field("id", &self.id)
            .field("entry", &self.entry)
            .field("nodes", &self.nodes.len())
            .field("edges", &self.edges.iter().map(Vec::len).sum::<usize>())
            .field("limits", &self.limits)
            .finish()
    }
}
