use crate::error::{Error, ErrorCode};
use crate::expression::Scope;
use crate::model::{Cardinality, compiled};

use super::super::condition;
use super::super::hit::Bindings;
use super::super::memory::{FactHandle, Memory};
use super::topology::Path;

pub(super) fn evaluate_condition(
    path: &Path,
    pattern_index: usize,
    prefix: &[FactHandle],
    candidate: FactHandle,
    memory: &Memory,
) -> Result<bool, Error> {
    let stage = &path.patterns[pattern_index];
    let Some(condition) = stage.condition.as_ref() else {
        return Ok(true);
    };
    let current_fact = memory
        .fact(candidate)
        .ok_or_else(|| missing_handle_error("current pattern FactHandle does not resolve"))?;

    let mut alpha_scope = Scope::new();
    alpha_scope.insert_fact(stage.binding.clone(), current_fact);
    let mut join_scope = None;

    for predicate in &condition.predicates {
        let matched = match predicate {
            compiled::Predicate::Alpha(expr) => condition::evaluate(expr, &alpha_scope)?,
            compiled::Predicate::Join(expr) => {
                let scope = join_scope.get_or_insert_with(|| {
                    build_scope(path, pattern_index, prefix, candidate, memory)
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
) -> Result<Scope<'a>, Error> {
    let mut scope = Scope::new();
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
    Ok(scope)
}

pub(super) fn build_bindings(
    path: &Path,
    handles: &[FactHandle],
    memory: &Memory,
) -> Result<Bindings, Error> {
    let mut bindings = Bindings::new();
    let mut handles = handles.iter();
    for stage in &path.patterns {
        if stage.cardinality == Cardinality::One {
            let handle = handles.next().ok_or_else(|| {
                missing_handle_error("Hit is missing a cardinality-one FactHandle")
            })?;
            if memory.fact(*handle).is_none() {
                return Err(missing_handle_error("Hit FactHandle does not resolve"));
            }
            bindings.insert(stage.binding.clone(), *handle);
        }
    }
    if handles.next().is_some() {
        return Err(missing_handle_error("Hit has an unexpected FactHandle"));
    }
    Ok(bindings)
}

pub(super) fn missing_handle_error(message: &str) -> Error {
    Error::new(ErrorCode::InvalidFact, message)
}
