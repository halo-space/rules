//! Optional adapters and the events retained by [`Collector`].

mod collector;
pub(super) mod hooks;
#[cfg(feature = "tracing")]
mod tracing;

pub use crate::runtime::Hits;
pub use collector::Collector;
#[cfg(feature = "tracing")]
pub use tracing::Tracing;

use std::sync::Arc;

use crate::Stats;

/// Borrowed rule notification. The identifier can be retained without
/// copying its text or keeping the compiled plan alive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule<'a> {
    /// A selected hit.
    Hit(&'a Arc<str>),
    /// A completed action and its zero-based index within the rule.
    Action(&'a Arc<str>, usize),
}

/// A deterministic execution event emitted by [`Collector`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Execution started with a Fact count.
    Start {
        rule_set_id: String,
        fact_count: usize,
    },
    /// A hit survived policy filtering.
    Hit { rule_id: Arc<str> },
    /// An action completed.
    Action {
        rule_id: Arc<str>,
        action_index: usize,
    },
    /// Execution failed.
    Error { message: String },
    /// Execution completed.
    Complete { stats: Stats },
}
