//! Optional adapters and the events retained by [`Collector`].

mod collector;
pub(super) mod hooks;
#[cfg(feature = "tracing")]
mod tracing;

pub use collector::Collector;
#[cfg(feature = "tracing")]
pub use tracing::Tracing;

use crate::Stats;

/// A deterministic execution event emitted by [`Collector`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Execution started with a Fact count.
    Start {
        rule_set_id: String,
        fact_count: usize,
    },
    /// A hit survived policy filtering.
    Hit { rule_id: String },
    /// An action completed.
    Action {
        rule_id: String,
        action_index: usize,
    },
    /// Execution failed.
    Error { message: String },
    /// Execution completed.
    Complete { stats: Stats },
}
