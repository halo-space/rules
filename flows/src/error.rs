//! Diagnostic codes, join details and serializable snapshots of [`crate::Error`].

use serde::{Deserialize, Serialize};

use crate::Error;

mod code;
pub(super) mod failure;
mod info;
pub(super) mod path;

pub use code::Code;
pub use info::Info;

/// Details for an input rejected by a join or an incomplete join at queue exhaustion.
/// The receiving node remains available through [`Error::node`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum Join {
    /// Upstream node and its one-based dispatch step.
    Input { node: String, step: usize },
    /// Absent upstream nodes, in the join's declaration order.
    Missing(Vec<String>),
}

pub(crate) fn invalid(message: impl Into<String>) -> Error {
    Error::new(Code::InvalidDefinition, message)
}

pub(crate) fn limit(name: &str, max: usize, actual: usize) -> Error {
    Error::new(
        Code::ResourceLimitExceeded,
        format!("resource limit '{name}' exceeded: maximum {max}, actual {actual}"),
    )
}
