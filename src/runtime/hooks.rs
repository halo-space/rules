use std::sync::Arc;

use super::hit::{Hit, Hits};
use crate::observer::Rule;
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

    pub(super) fn matches(&mut self, hits: &[Hit<'_>]) {
        if let Self::Observe(observer) = self {
            observer.on_matches(Hits(hits));
        }
    }

    pub(super) fn selected(&mut self, hits: &[Hit<'_>]) {
        if let Self::Observe(observer) = self {
            observer.on_selection(Hits(hits));
            // All hit notifications precede the first action, even on failure.
            for hit in hits {
                observer.on_rule(Rule::Hit(&hit.rule.id));
            }
        }
    }

    pub(super) fn matched(&mut self, sequence: usize) {
        if let Self::Explain(trace) = self {
            // The selected count is bounded by the already checked hit count.
            trace.rule(sequence).selected += 1;
        }
    }

    pub(super) fn action(&mut self, id: &Arc<str>, index: usize) {
        if let Self::Observe(observer) = self {
            observer.on_rule(Rule::Action(id, index));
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
