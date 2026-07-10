//! A lightweight rules engine.

mod cache;
mod compiler;
mod engine;
mod error;
mod expression;
mod limits;
mod model;
mod runtime;

pub use cache::Cache;
pub use engine::{Engine, IntoFacts, evaluate, evaluate_with_limits};
pub use error::{Error, ErrorCode};
pub use limits::Limits;
pub use model::{Event, Fact, FactRef, Invocation, Matched, Output, UpdatedFact};
