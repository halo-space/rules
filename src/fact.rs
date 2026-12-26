//! Named fact records, owned execution inputs and borrowed preflight checks.

mod check;
mod record;
mod shape;

use crate::{Error, Fact};

pub use check::Check;
pub use shape::Shape;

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
