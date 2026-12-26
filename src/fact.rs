//! Conversion of caller inputs to facts.

use crate::{Error, Fact};

/// Converts a single fact, a vector of facts or a host input into runtime facts.
pub trait Input {
    /// Converts the input into runtime facts.
    ///
    /// # Errors
    ///
    /// Returns an error when the input cannot be represented as valid facts.
    fn into_facts(self) -> Result<Vec<Fact>, Error>;
}

impl Input for Vec<Fact> {
    fn into_facts(self) -> Result<Vec<Fact>, Error> {
        Ok(self)
    }
}

impl Input for Fact {
    fn into_facts(self) -> Result<Vec<Fact>, Error> {
        Ok(vec![self])
    }
}
