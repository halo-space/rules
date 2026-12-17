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
    Join,
    ComponentExecution,
    Cancelled,
    DeadlineExceeded,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    code: ErrorCode,
    message: String,
    node: Option<String>,
    step: Option<usize>,
    cause: Option<Box<rules::Error>>,
}

impl Error {
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            node: None,
            step: None,
            cause: None,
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

    #[must_use]
    pub fn node(&self) -> Option<&str> {
        self.node.as_deref()
    }

    #[must_use]
    pub const fn step(&self) -> Option<usize> {
        self.step
    }

    pub(crate) fn with_cause(mut self, cause: rules::Error) -> Self {
        self.cause = Some(Box::new(cause));
        self
    }

    pub(crate) fn at_node(self, node: &str) -> Self {
        self.with_context(node, None)
    }

    pub(crate) fn with_context(mut self, node: &str, step: Option<usize>) -> Self {
        if self.node.as_deref() != Some(node) {
            self.message = format!("node '{node}': {}", self.message);
        }
        self.node = Some(node.to_owned());
        if step.is_some() {
            self.step = step;
        }
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.cause
            .as_deref()
            .map(|error| error as &dyn std::error::Error)
    }
}

pub(crate) fn invalid(message: impl Into<String>) -> Error {
    Error::new(ErrorCode::InvalidDefinition, message)
}

pub(crate) fn limit(name: &str, max: usize, actual: usize) -> Error {
    Error::new(
        ErrorCode::ResourceLimitExceeded,
        format!("resource limit '{name}' exceeded: maximum {max}, actual {actual}"),
    )
}
