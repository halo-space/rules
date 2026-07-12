use std::fmt;

use crate::Message;
use crate::error::{Error, invalid};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Route(String);

impl Route {
    /// Creates a non-empty route label.
    ///
    /// # Errors
    ///
    /// Returns an error when the label is empty or contains surrounding
    /// whitespace.
    pub fn new(label: impl Into<String>) -> Result<Self, Error> {
        let label = label.into();
        if label.is_empty() || label.trim() != label {
            return Err(invalid("route must be non-empty and trimmed"));
        }
        Ok(Self(label))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Route {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Emission {
    route: Route,
    message: Message,
}

impl Emission {
    #[must_use]
    pub const fn new(route: Route, message: Message) -> Self {
        Self { route, message }
    }

    #[must_use]
    pub const fn route(&self) -> &Route {
        &self.route
    }

    #[must_use]
    pub const fn message(&self) -> &Message {
        &self.message
    }

    pub(crate) fn into_parts(self) -> (Route, Message) {
        (self.route, self.message)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Emit(Vec<Emission>),
    Complete(Message),
}
