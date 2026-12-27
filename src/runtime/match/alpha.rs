use super::{Failure, Row, Stage, budget::Budget, condition};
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
            Mode::Exists => return retain(stage, budget),
            Mode::Not => return Ok(Vec::new()),
            Mode::One => budget.select(&mut selected, handle)?,
        }
    }
    if stage.pattern.mode == Mode::Not {
        return retain(stage, budget);
    }
    let mut output = budget.expand(stage.bindings.len(), selected.len())?;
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

fn retain<'rule>(
    stage: &Stage<'_, 'rule>,
    budget: &mut Budget,
) -> Result<Vec<Row<'rule>>, Failure> {
    let mut output = Vec::new();
    budget.reserve(&mut output, stage.bindings.len())?;
    output.extend_from_slice(stage.bindings);
    Ok(output)
}
