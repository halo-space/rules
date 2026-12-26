use std::collections::HashMap;

use super::{
    Bindings, FactHandle, Stage,
    budget::{Budget, push_bounded},
    condition,
    lookup::Index,
};
use crate::Error;
use crate::error::Code;
use crate::expression::Scope;
use crate::model::{
    Mode,
    compiled::{Condition, Predicate},
};
use crate::runtime::bindings;

type Cache = HashMap<(usize, FactHandle), bool>;

pub(super) fn run<'rule>(
    stage: &Stage<'_, 'rule>,
    budget: &mut Budget,
) -> Result<Vec<Bindings<'rule>>, Error> {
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
    let mut cache = Cache::new();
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
                if !matches(condition, scope, handle, &mut cache)? {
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

fn matches(
    condition: &Condition,
    scope: &Scope<'_>,
    handle: FactHandle,
    cache: &mut Cache,
) -> Result<bool, Error> {
    for (index, predicate) in condition.predicates.iter().enumerate() {
        let matched = match predicate {
            Predicate::Alpha(expr) => match cache.entry((index, handle)) {
                std::collections::hash_map::Entry::Occupied(entry) => *entry.get(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    *entry.insert(condition::evaluate(expr, scope)?)
                }
            },
            Predicate::Join(expr) => condition::evaluate(expr, scope)?,
        };
        if !matched {
            return Ok(false);
        }
    }
    Ok(true)
}
