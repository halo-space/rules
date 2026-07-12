use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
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
    ComponentExecution,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    code: ErrorCode,
    message: String,
}

impl Error {
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        self.code
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    pub(crate) fn at_node(self, node: &str) -> Self {
        Self::new(self.code, format!("node '{node}': {}", self.message))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

pub(crate) fn invalid(message: impl Into<String>) -> Error {
    Error::new(ErrorCode::InvalidDefinition, message)
}

pub(crate) fn limit(name: &str, max: usize, actual: usize) -> Error {
    Error::new(
        ErrorCode::ResourceLimitExceeded,
        format!("resource limit '{name}' exceeded: maximum {max}, actual {actual}"),
    )
}
