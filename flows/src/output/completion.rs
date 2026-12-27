use serde::Serialize;

use crate::{Message, Route};

mod wire;

/// A terminal message or an emission with no downstream target.
///
/// JSON requires a named object with `type`, `node` and `message`.
/// Only `unhandled` records include `route`, which is required.
#[derive(Debug, Clone, PartialEq, Serialize)]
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
