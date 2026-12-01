//! Deterministic DAG orchestration for reusable async components.

mod compile;
mod component;
mod context;
mod control;
pub mod decision;
mod definition;
mod error;
mod execution;
mod limits;
mod message;
mod outcome;
mod output;
mod plan;
mod registry;
mod run;

pub use component::{BoxFuture, Component, Factory};
pub use context::Context;
pub use control::{CancellationToken, RunOptions};
pub use error::{Error, ErrorCode};
pub use execution::ExecutionContext;
pub use limits::Limits;
pub use message::Message;
pub use outcome::{Emission, Outcome, Route};
pub use output::{Completion, Output};
pub use plan::Plan;
pub use registry::Registry;
pub use run::Runner;
