use std::collections::HashMap;

use super::super::{FactHandle, condition};
use crate::Error;
use crate::expression::{Expr, Scope};
use crate::model::compiled::Predicate;

/// A scan or lookup bucket visits each handle at most once per prefix.
pub(super) struct Memo(Option<HashMap<FactHandle, Progress>>);

impl Memo {
    pub(super) fn new(prefixes: usize) -> Self {
        Self((prefixes > 1).then(HashMap::new))
    }

    pub(super) fn matches(
        &mut self,
        handle: FactHandle,
        predicates: &[Predicate],
        scope: &Scope<'_>,
    ) -> Result<bool, Error> {
        let mut table = self.0.as_mut();
        let mut progress = &mut Progress::New;
        for (index, predicate) in predicates.iter().enumerate() {
            let matched = match predicate {
                Predicate::Join(expr) => condition::evaluate(expr, scope)?,
                Predicate::Alpha(expr) => {
                    // Probe once, and only if a preceding Join did not stop us.
                    if let Some(entries) = table.take() {
                        progress = entries.entry(handle).or_default();
                    }
                    progress.check(index, expr, scope)?
                }
            };
            if !matched {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// Reaching an Alpha proves all earlier Alphas passed for this candidate.
/// Joins between them still run in order for every prefix.
#[derive(Default)]
enum Progress {
    #[default]
    New,
    Passed(usize),
    Rejected(usize),
}

impl Progress {
    fn check(&mut self, index: usize, expr: &Expr, scope: &Scope<'_>) -> Result<bool, Error> {
        match *self {
            Self::Rejected(at) => return Ok(index < at),
            Self::Passed(at) if index <= at => return Ok(true),
            Self::New | Self::Passed(_) => {}
        }
        let passed = condition::evaluate(expr, scope)?;
        *self = if passed {
            Self::Passed(index)
        } else {
            Self::Rejected(index)
        };
        Ok(passed)
    }
}

#[cfg(test)]
mod tests;
