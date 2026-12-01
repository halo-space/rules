//! A lightweight rules engine.

mod cache;
mod compiler;
mod engine;
mod error;
mod expression;
mod limits;
mod model;
mod observer;
mod runtime;
pub mod schema;
#[cfg(feature = "tracing")]
mod tracing_observer;

#[cfg(feature = "internal-bench")]
#[doc(hidden)]
pub mod benchmark;

pub use cache::Cache;
pub use engine::{Engine, IntoFacts, evaluate, evaluate_with_limits};
pub use error::{Error, ErrorCode, ErrorLocation, ErrorPhase};
pub use limits::Limits;
pub use model::{Decision, Event, ExecutionStats, Fact, FactRef, Invocation, Matched, UpdatedFact};
pub use observer::{Collector, ExecutionEvent, Observer};
#[cfg(feature = "tracing")]
pub use tracing_observer::TracingObserver;
