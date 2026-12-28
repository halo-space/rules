//! Count stage visits separately for successful and failed explanations.
use rules::{Mode, explain, inspect};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Pattern {
    #[serde(rename = "type")]
    fact_type: String,
    mode: Mode,
    reached: usize,
    empty: usize,
    passed: usize,
    failed: usize,
    interrupted: usize,
}

impl From<inspect::Pattern<'_>> for Pattern {
    fn from(pattern: inspect::Pattern<'_>) -> Self {
        Self {
            fact_type: pattern.fact_type.to_owned(),
            mode: pattern.mode,
            reached: 0,
            empty: 0,
            passed: 0,
            failed: 0,
            interrupted: 0,
        }
    }
}

impl Pattern {
    pub fn record(&mut self, step: &explain::Pattern<'_>) {
        self.reached += 1;
        self.empty += usize::from(step.candidates == 0);
        self.passed += usize::from(step.bindings != 0);
    }

    pub fn failed(&mut self, step: explain::Step) {
        self.failed += 1;
        self.interrupted += usize::from(step.bindings.is_none());
    }
}
