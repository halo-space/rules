use std::sync::{Arc, Mutex, PoisonError};

use super::Step;

/// Shared by in-flight siblings. No guard crosses a callback or an await.
#[derive(Default)]
pub(crate) struct Trace(Mutex<Vec<Step>>);

impl Trace {
    pub(crate) fn start(&self, node: &Arc<str>, step: usize) {
        let mut steps = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        steps.push(Step {
            node: Arc::clone(node),
            step,
        });
    }

    pub(crate) fn finish(self) -> Vec<Step> {
        let mut steps = self.0.into_inner().unwrap_or_else(PoisonError::into_inner);
        // Sibling futures may start in a different order from dispatch.
        steps.sort_unstable_by_key(|call| call.step);
        steps
    }
}
