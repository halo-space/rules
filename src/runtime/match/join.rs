mod memo;

use super::{
    Bindings, Failure, Stage,
    budget::{Budget, push_bounded},
    lookup::Index,
};
use crate::Error;
use crate::error::Code;
use crate::model::Mode;
use crate::runtime::bindings;
use memo::Memo;

pub(super) fn run<'rule>(
    stage: &Stage<'_, 'rule>,
    budget: &mut Budget,
) -> Result<Vec<Bindings<'rule>>, Failure> {
    let pattern = stage.pattern;
    let index = match (&pattern.condition, pattern.mode) {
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
            .as_ref()
            .and_then(|index| index.candidates(prefix))
            .unwrap_or(stage.candidates);
        let mut filter = pattern
            .condition
            .as_ref()
            .map(|condition| {
                bindings::scope(
                    prefix,
                    stage.memory,
                    stage.payloads,
                    stage.vars,
                    stage.budget,
                )
                .map(|scope| (condition, scope))
            })
            .transpose()?;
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
            push_bounded(
                &mut output,
                stage.bind(prefix, handle),
                stage.max_bindings,
                "partial bindings",
            )?;
        }
        if matches!(
            (pattern.mode, found),
            (Mode::Exists, true) | (Mode::Not, false)
        ) {
            push_bounded(
                &mut output,
                prefix.clone(),
                stage.max_bindings,
                "partial bindings",
            )?;
        }
    }
    Ok(output)
}
