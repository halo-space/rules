use crate::{Message, Route};

#[derive(Debug, Clone, PartialEq)]
pub enum Completion {
    Explicit {
        node: String,
        message: Message,
    },
    Unhandled {
        node: String,
        route: Route,
        message: Message,
    },
}

impl Completion {
    #[must_use]
    pub fn node(&self) -> &str {
        match self {
            Self::Explicit { node, .. } | Self::Unhandled { node, .. } => node,
        }
    }

    #[must_use]
    pub const fn message(&self) -> &Message {
        match self {
            Self::Explicit { message, .. } | Self::Unhandled { message, .. } => message,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    id: String,
    steps: usize,
    completions: Vec<Completion>,
}

impl Output {
    pub(crate) const fn new(id: String, steps: usize, completions: Vec<Completion>) -> Self {
        Self {
            id,
            steps,
            completions,
        }
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    #[must_use]
    pub const fn steps(&self) -> usize {
        self.steps
    }

    #[must_use]
    pub fn completions(&self) -> &[Completion] {
        &self.completions
    }
}
