use super::{Code, Location};
use crate::Error;
use crate::json::record;

record! {
    /// A stable, serializable snapshot of one rules error.
    /// Unknown fields are rejected. Keep host extensions outside this object.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Info {
        code: Code,
        message: String,
        path: Option<String>,
        rule_id: Option<String>,
        location: Option<Location>,
    }
}

impl Info {
    #[must_use]
    pub const fn code(&self) -> Code {
        self.code
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    #[must_use]
    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    #[must_use]
    pub fn rule_id(&self) -> Option<&str> {
        self.rule_id.as_deref()
    }

    #[must_use]
    pub const fn location(&self) -> Option<&Location> {
        self.location.as_ref()
    }
}

impl From<&Error> for Info {
    fn from(error: &Error) -> Self {
        Self {
            code: error.code(),
            message: error.message().to_owned(),
            path: error.path().map(str::to_owned),
            rule_id: error.rule_id().map(str::to_owned),
            location: error.location().cloned(),
        }
    }
}
