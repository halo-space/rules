//! Check and preview a Flow definition without creating components.
//!
//! Supply a registry to resolve kinds and verify fixed handlers, or `None`
//! for structural validation alone. A preview borrows only registry labels.
//! Construction still validates factories. Execution determines actual paths.

use rules::json::Source;
use serde::Serialize;

use crate::{Error, Registry, Route, compile, limits::Compile};

/// Checks a graph with default compile limits. Discard the result for validation alone.
///
/// # Errors
///
/// Returns the first graph error, missing kind or invalid fixed handler.
pub fn graph<'s, 'r>(
    input: impl Into<Source<'s>>,
    registry: impl Into<Option<&'r Registry>>,
) -> Result<Graph<'r>, Error> {
    graph_with(input, registry, Compile::default())
}

/// Checks a graph with the same compile limits as [`crate::Runner::build_with`].
/// Factories, embedded rule compilers and user handlers are never called.
///
/// # Errors
///
/// Returns the first admission, topology, registration or fixed handler error.
pub fn graph_with<'s, 'r>(
    input: impl Into<Source<'s>>,
    registry: impl Into<Option<&'r Registry>>,
    limits: Compile,
) -> Result<Graph<'r>, Error> {
    compile::preview(input.into(), registry.into(), limits)
}

/// A configuration-free preview. Nodes and edges retain definition order.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Graph<'r> {
    pub id: String,
    pub entry: String,
    pub strict: bool,
    pub nodes: Vec<Node<'r>>,
    pub edges: Vec<Edge>,
}

/// One node with its declared wiring and the extent of static validation.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Node<'r> {
    pub id: String,
    pub kind: String,
    /// Ordered input sources. Empty for a node without a join.
    pub join: Vec<String>,
    /// Explicit exits as written, even if the component is still unknown.
    pub unhandled: Vec<String>,
    #[serde(flatten)]
    pub check: Check<'r>,
}

/// What inspection could verify beyond the graph structure.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum Check<'r> {
    /// No registry was supplied.
    Unchecked,
    /// Registered factory. Configuration and routes depend on construction.
    Deferred,
    /// The bound handler accepts the configuration and wiring.
    Checked {
        /// All fixed routes in handler order.
        routes: &'r [Route],
        /// All untargeted routes, including implicit exits, in handler order.
        exits: Vec<&'r Route>,
    },
}

/// An edge from the definition. Edges sharing a source and route preserve fan-out order.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Edge {
    pub from: String,
    pub route: String,
    pub to: String,
}
