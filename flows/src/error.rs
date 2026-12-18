use std::fmt;

mod code;

pub use code::Code;

/// Details for an input rejected by a join or an incomplete join at queue exhaustion.
/// The receiving node remains available through [`Error::node`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Join {
    /// Upstream node and its one-based dispatch step.
    Input { node: String, step: usize },
    /// Absent upstream nodes, in the join's declaration order.
    Missing(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    code: Code,
    message: String,
    node: Option<String>,
    step: Option<usize>,
    cause: Option<Box<rules::Error>>,
    join: Option<Box<Join>>,
}

impl Error {
    #[must_use]
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            node: None,
            step: None,
            cause: None,
            join: None,
        }
    }

    #[must_use]
    pub const fn code(&self) -> Code {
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

    /// Join provenance. The receiving join has no step until its component runs.
    #[must_use]
    pub fn join(&self) -> Option<&Join> {
        self.join.as_deref()
    }

    pub(crate) fn input(mut self, node: &str, step: usize) -> Self {
        self.message = format!("{} [source={node}, step={step}]", self.message);
        self.join = Some(Box::new(Join::Input {
            node: node.to_owned(),
            step,
        }));
        self
    }

    pub(crate) fn missing(node: &str, names: Vec<String>) -> Self {
        let mut error = Self::new(
            Code::Join,
            format!("join missing inputs from {}", names.join(", ")),
        )
        .at_node(node);
        error.join = Some(Box::new(Join::Missing(names)));
        error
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
    Error::new(Code::InvalidDefinition, message)
}

pub(crate) fn limit(name: &str, max: usize, actual: usize) -> Error {
    Error::new(
        Code::ResourceLimitExceeded,
        format!("resource limit '{name}' exceeded: maximum {max}, actual {actual}"),
    )
}
