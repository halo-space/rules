use super::{
    Failure, Row, Stage,
    budget::{Budget, expanded_count, push_bounded, reserve_bounded},
    condition,
};
use crate::Error;
use crate::expression::Scope;
use crate::model::{
    Mode,
    compiled::{Condition, Predicate},
};

/// Evaluate predicates independent of the prefix just once per candidate.
pub(super) fn run<'rule>(
    stage: &Stage<'_, 'rule>,
    condition: &Condition,
    budget: &mut Budget,
) -> Result<Vec<Row<'rule>>, Failure> {
    let mut selected = Vec::new();
    let mut scope = Scope::with(stage.payloads, stage.budget, 1);
    'candidate: for &handle in stage.candidates {
        budget.visit_candidate()?;
        let fact = stage
            .memory
            .fact(handle)
            .ok_or_else(|| Error::new(crate::error::Code::InvalidFact, "unknown candidate"))?;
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
        output.extend(
            selected
                .iter()
                .copied()
                .map(prefix.extend(&stage.pattern.binding)),
        );
    }
    Ok(output)
}

fn retain<'rule>(stage: &Stage<'_, 'rule>) -> Result<Vec<Row<'rule>>, Failure> {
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
