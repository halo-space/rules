use std::fmt;

use super::Phase;
use crate::Error;
use crate::expression;

/// The call stack owns each segment. Only an error materializes the path.
pub(crate) enum Path<'a> {
    Action(usize, usize, &'static str),
    Key(&'a Self, &'a str),
    Index(&'a Self, usize),
}

impl Path<'_> {
    pub(crate) fn locate(&self, error: Error, phase: Phase) -> Error {
        if error.path().is_some() {
            return error;
        }
        error.at(phase, self.to_string())
    }
}

impl fmt::Display for Path<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Action(rule, action, field) => write!(f, "rules[{rule}].then[{action}].{field}"),
            Self::Key(parent, key) if expression::is_identifier(key) => write!(f, "{parent}.{key}"),
            Self::Key(parent, key) => {
                let key = serde_json::to_string(key).map_err(|_| fmt::Error)?;
                write!(f, "{parent}[{key}]")
            }
            Self::Index(parent, index) => write!(f, "{parent}[{index}]"),
        }
    }
}
