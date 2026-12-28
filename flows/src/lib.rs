//! Deterministic DAG orchestration for reusable async components.
//!
//! Register handlers with [`Registry::bind`] or configured components with
//! [`Registry::register`]. Preview wiring with [`inspect::graph`] without
//! constructing components. Build once with [`Runner::build`] and execute with
//! [`Runner::run`]. Component implementations use [`flow::Node`] and
//! [`flow::BoxFuture`]. Hosts supply [`run::Input`] and [`run::Options`].

mod compile;
mod component;
pub mod decision;
mod definition;
mod depth;
mod emit;
pub mod error;
pub mod explain;
mod fields;
pub mod flow;
pub mod inspect;
pub mod limits;
mod message;
pub mod observer;
mod outcome;
mod output;
mod plan;
mod record;
mod registry;
mod route;
pub mod run;
mod size;
mod stats;
mod vars;

use plan::Plan;

pub use component::{Component, Factory};
pub use emit::Emit;
pub use error::failure::Error;
pub use limits::config::Limits;
pub use message::Message;
pub use observer::hooks::Observer;
pub use outcome::Outcome;
pub use output::{Completion, Output};
pub use registry::Registry;
pub use route::Route;
pub use run::runner::Runner;
pub use stats::Stats;
pub use vars::Vars;
