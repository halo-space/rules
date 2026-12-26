use std::fmt;

use super::{Code, Info, Join};

/// A graph or execution failure, including the originating rule error when available.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    code: Code,
    message: String,
    path: Option<Box<str>>,
    node: Option<Box<str>>,
    step: Option<usize>,
    pub(super) cause: Option<Box<rules::Error>>,
    join: Option<Box<Join>>,
}

impl Error {
    #[must_use]
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            path: None,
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

    /// Returns a serializable snapshot for a process or transport boundary.
    #[must_use]
    pub fn info(&self) -> Info {
        Info::from(self)
    }

    /// The affected definition field or decision input, when known.
    /// Input paths start at `payload` of the executing node, e.g. `payload[1].id`.
    #[must_use]
    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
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

    pub(crate) fn at(mut self, path: impl Into<Box<str>>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub(crate) fn under(mut self, mut prefix: String) -> Self {
        if let Some(field) = self.path().filter(|path| *path != "$") {
            if !field.starts_with('[') {
                prefix.push('.');
            }
            prefix.push_str(field);
        }
        self.path = Some(prefix.into_boxed_str());
        self
    }

    pub(crate) fn at_node(self, node: &str) -> Self {
        self.with_context(node, None)
    }

    pub(crate) fn with_context(mut self, node: &str, step: Option<usize>) -> Self {
        if self.node.as_deref() != Some(node) {
            self.message = format!("node '{node}': {}", self.message);
        }
        self.node = Some(node.into());
        if step.is_some() {
            self.step = step;
        }
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)?;
        if let Some(path) = self.path() {
            write!(formatter, " [path={path}]")?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {
    /// Returns the original rule error only for decision-node failures.
    /// Ordinary component errors have no implicit source.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.cause
            .as_deref()
            .map(|error| error as &dyn std::error::Error)
    }
}
