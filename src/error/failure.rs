use std::fmt::{self, Display, Formatter};

use super::{Code, Info, Location, Phase};

/// A rules failure with its original source path and optional execution location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    code: Code,
    message: String,
    path: Option<String>,
    rule_id: Option<String>,
    location: Option<Location>,
}

impl Error {
    #[must_use]
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            path: None,
            rule_id: None,
            location: None,
        }
    }

    /// Supplies the failing field when a host converts a custom [`crate::fact::Input`].
    #[must_use]
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }

    pub(crate) fn at(mut self, phase: Phase, path: impl Into<String>) -> Self {
        match &self.location {
            None => {
                self.location = Some(Location {
                    phase,
                    path: self.path.take().unwrap_or_else(|| path.into()),
                });
            }
            // Keep the budget name in the limit location and the source in path.
            Some(location) if location.phase == Phase::Limit && self.path.is_none() => {
                self.path = Some(path.into());
            }
            Some(_) => {}
        }
        self
    }

    #[must_use]
    pub(crate) fn with_rule_id(mut self, rule_id: impl Into<String>) -> Self {
        self.rule_id = Some(rule_id.into());
        self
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

    /// Returns the original input path, when known.
    #[must_use]
    pub fn path(&self) -> Option<&str> {
        self.path.as_deref().or_else(|| {
            self.location
                .as_ref()
                .filter(|location| location.phase != Phase::Limit)
                .map(Location::path)
        })
    }

    #[must_use]
    pub fn rule_id(&self) -> Option<&str> {
        self.rule_id.as_deref()
    }

    /// Returns structured location metadata when available.
    #[must_use]
    pub const fn location(&self) -> Option<&Location> {
        self.location.as_ref()
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)?;
        if let Some(rule_id) = &self.rule_id {
            write!(f, " [rule={rule_id}]")?;
        }
        if let Some(path) = &self.path {
            write!(f, " [path={path}]")?;
        }
        if let Some(location) = &self.location {
            write!(
                f,
                " [phase={:?}, location={}]",
                location.phase, location.path
            )?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}
