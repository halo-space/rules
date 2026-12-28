mod memo;

use super::{Failure, Row, Stage, budget::Budget, lookup::Index};
use crate::Error;
use crate::error::Code;
use crate::expression::Scope;
use crate::model::{Mode, compiled::Condition};
use crate::runtime::bindings;
use memo::Memo;

/// A single extracted equality can only read the candidate and one prior fact.
/// Keep the original row for output and use the normal evaluator even on fallback.
fn scope<'a>(
    stage: &Stage<'a, 'a>,
    condition: &'a Condition,
    prefix: &Row<'a>,
) -> Result<Scope<'a>, Error> {
    if prefix.len() > 1
        && condition.predicates.len() == 1
        && let [key] = condition.lookups.as_slice()
        && let Some(fact) = prefix
            .get(&key.binding)
            .and_then(|id| stage.memory.fact(id))
    {
        let mut scope = Scope::with(stage.payloads, stage.budget, 1);
        scope.insert_fact(&key.binding, fact);
        return Ok(scope);
    }
    bindings::scope(
        prefix,
        stage.memory,
        stage.payloads,
        stage.vars,
        stage.budget,
    )
}

pub(super) fn run<'rule>(
    stage: &Stage<'_, 'rule>,
    budget: &mut Budget,
) -> Result<Vec<Row<'rule>>, Failure> {
    let pattern = stage.pattern;
    let mut index = match (&pattern.condition, pattern.mode) {
        (Some(condition), Mode::One) => Index::build(
            &condition.lookups,
            stage.candidates,
            stage.memory,
            stage.budget.values,
            budget,
        )?,
        _ => None,
    };
    let mut memo = Memo::new(stage.bindings.len());
    let mut output = Vec::new();
    for prefix in stage.bindings {
        let candidates = index
            .as_mut()
            .and_then(|index| index.candidates(prefix))
            .unwrap_or(stage.candidates);
        let mut filter = match &pattern.condition {
            Some(condition) if !candidates.is_empty() => {
                let scope = scope(stage, condition, prefix)?;
                Some((condition, scope))
            }
            _ => None,
        };
        let mut bind = prefix.extend(&pattern.binding);
        let mut found = false;
        for &handle in candidates {
            budget.visit_candidate()?;
            if let Some((condition, scope)) = &mut filter {
                let fact = stage
                    .memory
                    .fact(handle)
                    .ok_or_else(|| Error::new(Code::InvalidFact, "unknown candidate"))?;
                scope.insert_fact(&pattern.binding, fact);
                if !memo.matches(handle, &condition.predicates, scope)? {
                    continue;
                }
            }
            if pattern.mode != Mode::One {
                found = true;
                break;
            }
            budget.reserve(&mut output, 1)?;
            output.push(bind(handle));
        }
        if matches!(
            (pattern.mode, found),
            (Mode::Exists, true) | (Mode::Not, false)
        ) {
            budget.reserve(&mut output, 1)?;
            output.push(prefix.clone());
        }
    }
    Ok(output)
}
