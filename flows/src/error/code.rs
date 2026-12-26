use serde::{Deserialize, Serialize};

/// Flow definition and execution errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    /// The flow definition JSON is malformed.
    InvalidJson,
    /// The graph shape violates the flow contract.
    InvalidDefinition,
    DuplicateNode,
    DuplicateComponent,
    UnknownComponent,
    InvalidConfiguration,
    UnsupportedRoute,
    Cycle,
    UnreachableNode,
    /// A configured resource boundary rejected the work.
    ResourceLimitExceeded,
    InvalidMessage,
    Join,
    /// A host component returned an execution failure.
    ComponentExecution,
    /// The caller cooperatively stopped the current run.
    Cancelled,
    /// The current run reached its deadline.
    DeadlineExceeded,
}
