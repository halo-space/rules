use serde::Serialize;

mod wire;

/// Details for an input rejected by a join or an incomplete join at queue exhaustion.
/// The receiving node remains available through [`crate::Error::node`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum Join {
    /// Upstream node and its one-based dispatch step.
    Input { node: String, step: usize },
    /// Absent upstream nodes, in the join's declaration order.
    Missing(Vec<String>),
}
