use std::sync::Arc;

use super::{Event, Rule};
use crate::{Error, Observer, Stats};

/// Built-in observer that retains each event in memory.
/// All hits and actions for a compiled rule share its identifier.
/// Reusing a collector appends to its history.
/// For totals alone, read [`Decision::stats`](crate::Decision::stats) directly.
#[derive(Debug, Default)]
pub struct Collector {
    events: Vec<Event>,
}

impl Collector {
    /// Creates an empty collector.
    #[must_use]
    pub const fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Returns collected events.
    #[must_use]
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    // Manual string callbacks can reuse a buffer for different IDs.
    fn id(&self, id: &str) -> Arc<str> {
        match self.events.last() {
            Some(Event::Hit { rule_id } | Event::Action { rule_id, .. })
                if rule_id.as_ref() == id =>
            {
                Arc::clone(rule_id)
            }
            _ => Arc::from(id),
        }
    }
}

impl Observer for Collector {
    fn on_start(&mut self, rule_set_id: &str, fact_count: usize) {
        self.events.push(Event::Start {
            rule_set_id: rule_set_id.to_owned(),
            fact_count,
        });
    }

    fn on_rule(&mut self, rule: Rule<'_>) {
        self.events.push(match rule {
            Rule::Hit(id) => Event::Hit {
                rule_id: Arc::clone(id),
            },
            Rule::Action(id, action_index) => Event::Action {
                rule_id: Arc::clone(id),
                action_index,
            },
        });
    }

    fn on_hit(&mut self, rule_id: &str) {
        self.events.push(Event::Hit {
            rule_id: self.id(rule_id),
        });
    }

    fn on_action(&mut self, rule_id: &str, action_index: usize) {
        self.events.push(Event::Action {
            rule_id: self.id(rule_id),
            action_index,
        });
    }

    fn on_error(&mut self, error: &Error) {
        self.events.push(Event::Error {
            message: error.to_string(),
        });
    }

    fn on_complete(&mut self, stats: &Stats) {
        self.events.push(Event::Complete { stats: *stats });
    }
}
