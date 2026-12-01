#![cfg(feature = "tracing")]

use crate::{Error, ExecutionStats, Observer};

/// Observer adapter that emits structured events through the `tracing` crate.
#[derive(Debug, Default)]
pub struct TracingObserver;

impl Observer for TracingObserver {
    fn on_start(&mut self, rule_set_id: &str, fact_count: usize) {
        tracing::info!(rule_set_id, fact_count, "rules execution started");
    }
    fn on_hit(&mut self, rule_id: &str) {
        tracing::debug!(rule_id, "rule hit selected");
    }
    fn on_action(&mut self, rule_id: &str, action_index: usize) {
        tracing::debug!(rule_id, action_index, "rule action completed");
    }
    fn on_error(&mut self, error: &Error) {
        tracing::error!(code = ?error.code(), message = %error, "rules execution failed");
    }
    fn on_complete(&mut self, stats: &ExecutionStats) {
        tracing::info!(?stats, "rules execution completed");
    }
}
