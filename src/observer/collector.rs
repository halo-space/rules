use super::Event;
use crate::{Error, Observer, Stats};

/// Built-in observer that retains each event in memory.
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
}

impl Observer for Collector {
    fn on_start(&mut self, rule_set_id: &str, fact_count: usize) {
        self.events.push(Event::Start {
            rule_set_id: rule_set_id.to_owned(),
            fact_count,
        });
    }
    fn on_hit(&mut self, rule_id: &str) {
        self.events.push(Event::Hit {
            rule_id: rule_id.to_owned(),
        });
    }
    fn on_action(&mut self, rule_id: &str, action_index: usize) {
        self.events.push(Event::Action {
            rule_id: rule_id.to_owned(),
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
