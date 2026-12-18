use super::hit::Hit;
use crate::{Decision, Error, Observer, explain::Trace};

/// Only explicitly explained runs collect pattern rows.
pub(crate) enum Hooks<'run, 'plan> {
    Silent,
    Observe(&'run mut dyn Observer),
    Explain(&'run mut Trace<'plan>),
}

impl<'plan> Hooks<'_, 'plan> {
    pub(super) fn start(&mut self, id: &str, count: usize) {
        if let Self::Observe(observer) = self {
            observer.on_start(id, count);
        }
    }

    pub(super) fn trace(&mut self) -> Option<&mut Trace<'plan>> {
        match self {
            Self::Explain(trace) => Some(trace),
            Self::Silent | Self::Observe(_) => None,
        }
    }

    pub(super) fn selected(&mut self, hits: &[Hit]) {
        match self {
            Self::Silent => {}
            Self::Observe(observer) => {
                for hit in hits {
                    observer.on_hit(&hit.rule_id);
                }
            }
            Self::Explain(trace) => trace.select(hits.iter().map(|hit| hit.sequence)),
        }
    }

    pub(super) fn action(&mut self, id: &str, index: usize) {
        if let Self::Observe(observer) = self {
            observer.on_action(id, index);
        }
    }

    pub(super) fn finish(self, result: &Result<Decision, Error>) {
        if let Self::Observe(observer) = self {
            match result {
                Ok(decision) => observer.on_complete(&decision.stats),
                Err(error) => observer.on_error(error),
            }
        }
    }
}
