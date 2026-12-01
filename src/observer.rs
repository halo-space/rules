use crate::{Error, ExecutionStats};

/// A deterministic execution event emitted by [`Collector`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutionEvent {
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
    Complete { stats: ExecutionStats },
}

/// Built-in observer that stores deterministic events in memory.
#[derive(Debug, Default)]
pub struct Collector {
    events: Vec<ExecutionEvent>,
}

impl Collector {
    /// Creates an empty collector.
    #[must_use]
    pub const fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Returns collected events.
    #[must_use]
    pub fn events(&self) -> &[ExecutionEvent] {
        &self.events
    }
}

impl Observer for Collector {
    fn on_start(&mut self, rule_set_id: &str, fact_count: usize) {
        self.events.push(ExecutionEvent::Start {
            rule_set_id: rule_set_id.to_owned(),
            fact_count,
        });
    }
    fn on_hit(&mut self, rule_id: &str) {
        self.events.push(ExecutionEvent::Hit {
            rule_id: rule_id.to_owned(),
        });
    }
    fn on_action(&mut self, rule_id: &str, action_index: usize) {
        self.events.push(ExecutionEvent::Action {
            rule_id: rule_id.to_owned(),
            action_index,
        });
    }
    fn on_error(&mut self, error: &Error) {
        self.events.push(ExecutionEvent::Error {
            message: error.to_string(),
        });
    }
    fn on_complete(&mut self, stats: &ExecutionStats) {
        self.events.push(ExecutionEvent::Complete { stats: *stats });
    }
}

/// Synchronous execution callbacks for metrics and tracing.
pub trait Observer {
    /// Called after input validation and before matching starts.
    fn on_start(&mut self, _rule_set_id: &str, _fact_count: usize) {}

    /// Called when a hit survives hit-policy filtering.
    fn on_hit(&mut self, _rule_id: &str) {}

    /// Called after one action completes successfully.
    fn on_action(&mut self, _rule_id: &str, _action_index: usize) {}

    /// Called when an execution fails after `on_start`.
    fn on_error(&mut self, _error: &Error) {}

    /// Called after a complete Decision passes output limits.
    fn on_complete(&mut self, _stats: &ExecutionStats) {}
}
