use crate::{Error, Stats};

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
    fn on_complete(&mut self, _stats: &Stats) {}
}
