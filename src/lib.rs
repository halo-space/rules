//! A lightweight rules engine.

mod cache;
mod compiler;
mod engine;
pub mod error;
pub mod explain;
mod expression;
pub mod inspect;
pub mod json;
mod limits;
mod model;
pub mod observer;
mod runtime;
pub mod schema;
mod size;
pub mod stats;
#[cfg(feature = "tracing")]
mod tracing_observer;

#[cfg(feature = "internal-bench")]
#[doc(hidden)]
pub mod benchmark;

pub use cache::Cache;
pub use compiler::Compiler;
pub use engine::{Engine, IntoFacts, evaluate, evaluate_with_limits};
pub use error::{Error, ErrorCode};
pub use limits::Limits;
pub use model::{Decision, Event, Fact, FactRef, Invocation, Matched, Mode, Policy, UpdatedFact};
pub use observer::{Collector, Observer};
pub use stats::Stats;
#[cfg(feature = "tracing")]
pub use tracing_observer::TracingObserver;
