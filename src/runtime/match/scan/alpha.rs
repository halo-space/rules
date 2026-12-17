use crate::error::Error;
use crate::expression::Scope;
use crate::model::{
    Mode,
    compiled::{Condition, Predicate},
};
use crate::runtime::condition;
use crate::runtime::r#match::budget::{Budget, expanded_count, push_bounded, reserve_bounded};

use super::{Bindings, Stage};

/// Evaluate predicates independent of the prefix just once per candidate.
pub(super) fn run(
    stage: &Stage<'_>,
    condition: &Condition,
    budget: &mut Budget,
) -> Result<Vec<Bindings>, Error> {
    let mut selected = Vec::new();
    let mut scope = Scope::with(stage.payloads).with_calls(stage.calls);
    'candidate: for &handle in stage.candidates {
        budget.visit_candidate()?;
        let fact = stage
            .memory
            .fact(handle)
            .ok_or_else(|| Error::new(crate::ErrorCode::InvalidFact, "unknown candidate"))?;
        scope.insert_fact(&stage.pattern.binding, fact);
        for predicate in &condition.predicates {
            let Predicate::Alpha(expr) = predicate else {
                unreachable!("alpha stage contains a join")
            };
            if !condition::evaluate(expr, &scope)? {
                continue 'candidate;
            }
        }
        match stage.pattern.mode {
            Mode::Exists => return retain(stage),
            Mode::Not => return Ok(Vec::new()),
            Mode::One => push_bounded(
                &mut selected,
                handle,
                stage.max_bindings,
                "partial bindings",
            )?,
        }
    }
    if stage.pattern.mode == Mode::Not {
        return retain(stage);
    }
    let count = expanded_count(stage.bindings.len(), selected.len(), stage.max_bindings)?;
    let mut output = Vec::new();
    reserve_bounded(&mut output, count, stage.max_bindings, "partial bindings")?;
    for prefix in stage.bindings {
        for &handle in &selected {
            output.push(stage.bind(prefix, handle));
        }
    }
    Ok(output)
}

fn retain(stage: &Stage<'_>) -> Result<Vec<Bindings>, Error> {
    let mut output = Vec::new();
    reserve_bounded(
        &mut output,
        stage.bindings.len(),
        stage.max_bindings,
        "partial bindings",
    )?;
    output.extend_from_slice(stage.bindings);
    Ok(output)
}
