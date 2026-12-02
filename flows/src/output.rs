use crate::{Message, Route};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Completion {
    Complete {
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
            Self::Complete { node, .. } | Self::Unhandled { node, .. } => node,
        }
    }

    #[must_use]
    pub const fn message(&self) -> &Message {
        match self {
            Self::Complete { message, .. } | Self::Unhandled { message, .. } => message,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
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
