//! A lightweight rules engine.

mod compiler;
mod engine;
mod error;
mod expression;
mod model;
mod runtime;

pub use engine::{Engine, IntoFacts, evaluate};
pub use error::{Error, ErrorCode};
pub use model::{Event, Fact, FactRef, Invocation, Matched, Output, UpdatedFact};
