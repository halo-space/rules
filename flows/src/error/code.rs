/// Flow definition and execution errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    InvalidJson,
    InvalidDefinition,
    DuplicateNode,
    DuplicateComponent,
    UnknownComponent,
    InvalidConfiguration,
    UnsupportedRoute,
    Cycle,
    UnreachableNode,
    ResourceLimitExceeded,
    InvalidMessage,
    Join,
    ComponentExecution,
    Cancelled,
    DeadlineExceeded,
}
