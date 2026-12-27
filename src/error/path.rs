use std::fmt;

use super::Phase;
use crate::Error;
use crate::expression;

/// The call stack owns each segment. Only an error materializes the path.
pub(crate) enum Path<'a> {
    Root,
    Action(usize, usize, &'static str),
    Key(&'a Self, &'a str),
    Index(&'a Self, usize),
}

impl Path<'_> {
    fn prefix(&self, f: &mut fmt::Formatter<'_>, separator: &str) -> fmt::Result {
        if matches!(self, Self::Root) {
            return Ok(());
        }
        fmt::Display::fmt(self, f)?;
        f.write_str(separator)
    }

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
            Self::Root => f.write_str("$"),
            Self::Action(rule, action, field) => write!(f, "rules[{rule}].then[{action}].{field}"),
            Self::Key(parent, key) if expression::is_identifier(key) => {
                parent.prefix(f, ".")?;
                f.write_str(key)
            }
            Self::Key(parent, key) => {
                parent.prefix(f, "")?;
                let key = serde_json::to_string(key).map_err(|_| fmt::Error)?;
                write!(f, "[{key}]")
            }
            Self::Index(parent, index) => {
                parent.prefix(f, "")?;
                write!(f, "[{index}]")
            }
        }
    }
}
