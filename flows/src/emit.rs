use crate::{Message, Route};

#[derive(Debug, Clone, PartialEq)]
pub struct Emit {
    route: Route,
    message: Message,
}

impl Emit {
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
