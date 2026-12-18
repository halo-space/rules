use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use super::Step;
use crate::Plan;

/// Only explained runs allocate a log. No guard crosses a callback or await.
#[derive(Default)]
pub(crate) struct Trace(Mutex<Vec<(usize, usize)>>);

impl Trace {
    pub(crate) fn start(&self, node: usize, step: usize) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((step, node));
    }

    pub(crate) fn finish(self, plan: &Plan) -> Vec<Step> {
        let mut calls = self.0.into_inner().unwrap_or_else(PoisonError::into_inner);
        calls.sort_unstable_by_key(|&(step, _)| step);
        let mut names = HashMap::new();
        calls
            .into_iter()
            .map(|(step, index)| {
                let name = names
                    .entry(index)
                    .or_insert_with(|| Arc::from(plan.nodes[index].id.as_str()));
                Step {
                    node: Arc::clone(name),
                    step,
                }
            })
            .collect()
    }
}
