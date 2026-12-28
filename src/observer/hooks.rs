use super::{Hits, Rule};
use crate::{Error, Stats};

/// Synchronous execution callbacks for metrics and tracing.
pub trait Observer {
    /// Called after input validation and before matching starts.
    fn on_start(&mut self, _rule_set_id: &str, _fact_count: usize) {}

    /// All hits in declaration and binding order, after matching succeeds
    /// and before policy selection. This includes hits the policy may discard.
    fn on_matches(&mut self, _hits: Hits<'_>) {}

    /// All selected hits in execution order, before individual hit callbacks.
    /// A successful empty selection is reported. A policy error skips this call.
    fn on_selection(&mut self, _hits: Hits<'_>) {}

    /// Dispatches each rule notification to `on_hit` or `on_action`.
    /// Override this instead of those callbacks to retain shared identifiers.
    fn on_rule(&mut self, rule: Rule<'_>) {
        match rule {
            Rule::Hit(id) => self.on_hit(id),
            Rule::Action(id, index) => self.on_action(id, index),
        }
    }

    /// Called when a hit survives hit-policy filtering.
    fn on_hit(&mut self, _rule_id: &str) {}

    /// Called after one action completes successfully.
    fn on_action(&mut self, _rule_id: &str, _action_index: usize) {}

    /// Called when an execution fails after `on_start`.
    fn on_error(&mut self, _error: &Error) {}

    /// Called after a complete Decision passes output limits.
    fn on_complete(&mut self, _stats: &Stats) {}
}
