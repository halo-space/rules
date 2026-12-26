//! Built-in decision nodes for executing inline rule sets.

mod config;
mod error;
mod factory;
mod input;
mod output;
mod run;

pub use factory::Factory;

use crate::{Error, Registry};

pub const KIND: &str = "decision";
pub const MATCHED: &str = "matched";
pub const UNMATCHED: &str = "unmatched";

/// Registers a decision factory with the default rule compiler.
///
/// # Errors
///
/// Returns an error when `decision` is already registered.
pub fn register(registry: &mut Registry) -> Result<(), Error> {
    registry.register(KIND, Factory::default())
}
