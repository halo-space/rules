use std::fmt;

use crate::Error;
use crate::error::invalid;
use serde::de::Error as DeError;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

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
        Self::check(&label)?;
        Ok(Self(label))
    }

    pub(crate) fn check(label: &str) -> Result<(), Error> {
        if label.is_empty() || label.trim() != label {
            return Err(invalid("route must be non-empty and trimmed"));
        }
        Ok(())
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Serialize for Route {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Route {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let label = String::deserialize(deserializer)?;
        Self::new(label).map_err(D::Error::custom)
    }
}

impl fmt::Display for Route {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
