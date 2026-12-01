use crate::error::{Error, ErrorCode};
use crate::expression::Scope;
use crate::model::{Cardinality, compiled};
use serde_json::Value;
use std::collections::HashMap;

use super::super::condition;
use super::super::memory::{FactHandle, Memory};
use super::layout::Path;

pub(super) fn evaluate_condition(
    path: &Path,
    pattern_index: usize,
    prefix: &[FactHandle],
    candidate: FactHandle,
    memory: &Memory,
    payloads: &HashMap<String, Value>,
) -> Result<bool, Error> {
    let stage = &path.patterns[pattern_index];
    let Some(condition) = stage.condition.as_ref() else {
        return Ok(true);
    };
    let current_fact = memory
        .fact(candidate)
        .ok_or_else(|| missing_handle_error("current pattern FactHandle does not resolve"))?;

    let mut alpha_scope = Scope::new();
    for (name, value) in payloads {
        alpha_scope.insert_ref(name.clone(), value);
    }
    alpha_scope.insert_fact(stage.binding.clone(), current_fact);
    let mut join_scope = None;

    for predicate in &condition.predicates {
        let matched = match predicate {
            compiled::Predicate::Alpha(expr) => condition::evaluate(expr, &alpha_scope)?,
            compiled::Predicate::Join(expr) => {
                let scope = join_scope.get_or_insert_with(|| {
                    build_scope(path, pattern_index, prefix, candidate, memory, payloads)
                });
                let scope = match scope {
                    Ok(scope) => scope,
                    Err(error) => return Err(error.clone()),
                };
                condition::evaluate(expr, scope)?
            }
        };
        if !matched {
            return Ok(false);
        }
    }
    Ok(true)
}

fn build_scope<'a>(
    path: &Path,
    pattern_index: usize,
    prefix: &[FactHandle],
    candidate: FactHandle,
    memory: &'a Memory,
    payloads: &'a HashMap<String, Value>,
) -> Result<Scope<'a>, Error> {
    let mut scope = Scope::new();
    for (name, value) in payloads {
        scope.insert_ref(name.clone(), value);
    }
    let mut handles = prefix.iter();
    for stage in &path.patterns[..pattern_index] {
        if stage.cardinality == Cardinality::One {
            let handle = handles.next().ok_or_else(|| {
                missing_handle_error("bound prefix is missing a cardinality-one FactHandle")
            })?;
            let fact = memory
                .fact(*handle)
                .ok_or_else(|| missing_handle_error("bound FactHandle does not resolve"))?;
            scope.insert_fact(stage.binding.clone(), fact);
        }
    }
    if handles.next().is_some() {
        return Err(missing_handle_error(
            "bound prefix has an unexpected FactHandle",
        ));
    }
    let current = &path.patterns[pattern_index];
    let fact = memory
        .fact(candidate)
        .ok_or_else(|| missing_handle_error("current pattern FactHandle does not resolve"))?;
    scope.insert_fact(current.binding.clone(), fact);
    let required_vars = path.patterns[pattern_index]
        .condition
        .as_ref()
        .map(|condition| super::super::bindings::condition_vars(condition, &path.terminal.vars))
        .unwrap_or_default();
    super::super::bindings::insert_vars_for(&mut scope, &path.terminal.vars, &required_vars)?;
    Ok(scope)
}

pub(super) fn missing_handle_error(message: &str) -> Error {
    Error::new(ErrorCode::InvalidFact, message)
}
