//! A lightweight rules engine.

mod action;
mod compiler;
mod engine;
mod error;
mod expression;
mod model;
mod runtime;

pub use engine::{Engine, evaluate};
pub use error::{Error, ErrorCode};
pub use model::{Event, Fact, Invocation, Matched, Output, UpdatedFact};
