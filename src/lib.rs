//! A lightweight rules engine.
//!
//! Start with [`Engine::build`] and [`Engine::execute`]. Configure functions and
//! limits through [`Compiler`]. Implement [`fact::Input`] for custom input types.
//! Read [`Decision::stats`] for totals, use [`Observer`] for live notifications,
//! or call [`Engine::explain`] to retain the matching steps from one execution.

mod cache;
mod compiler;
mod engine;
pub mod error;
pub mod explain;
mod expression;
pub mod fact;
pub mod inspect;
pub mod json;
pub mod limits;
mod model;
pub mod observer;
mod runtime;
mod schema;
mod size;
mod stats;

pub use cache::Cache;
pub use compiler::Compiler;
pub use engine::Engine;
pub use error::failure::Error;
pub use limits::config::Limits;
pub use model::{Command, Decision, Event, Fact, FactRef, Matched, Mode, Policy, Update};
pub use observer::hooks::Observer;
pub use stats::Stats;
