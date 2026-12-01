use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::expression::{Scope, evaluate};
use crate::model::{FactRef, Matched, compiled};

use super::hit::Hit;
use super::memory::Memory;

pub(super) fn matched(hit: &Hit, memory: &Memory) -> Result<Matched, Error> {
    Ok(Matched {
        rule_id: hit.rule_id.clone(),
        bindings: facts(hit, memory)?,
    })
}

pub(super) fn facts(hit: &Hit, memory: &Memory) -> Result<BTreeMap<String, FactRef>, Error> {
    hit.bindings
        .iter()
        .map(|(binding, handle)| {
            let fact = memory.fact(*handle).ok_or_else(|| {
                Error::new(
                    ErrorCode::InvalidFact,
                    format!("Hit binding `{binding}` references an unknown FactHandle"),
                )
                .with_rule_id(hit.rule_id.clone())
            })?;
            Ok((
                binding.clone(),
                FactRef {
                    fact_type: fact.fact_type.clone(),
                    id: fact.id.clone(),
                },
            ))
        })
        .collect()
}

pub(super) fn scope<'a>(
    hit: &Hit,
    memory: &'a Memory,
    payloads: &'a std::collections::HashMap<String, Value>,
    vars: &[compiled::Var],
) -> Result<Scope<'a>, Error> {
    let mut scope = Scope::new();
    for (name, value) in payloads {
        scope.insert_ref(name.clone(), value);
    }
    for (binding, handle) in &hit.bindings {
        let fact = memory.fact(*handle).ok_or_else(|| {
            Error::new(
                ErrorCode::InvalidFact,
                format!("Hit binding `{binding}` references an unknown FactHandle"),
            )
            .with_rule_id(hit.rule_id.clone())
        })?;
        scope.insert_fact(binding.clone(), fact);
    }
    insert_vars(&mut scope, vars)?;
    Ok(scope)
}

pub(super) fn insert_vars(scope: &mut Scope<'_>, vars: &[compiled::Var]) -> Result<(), Error> {
    let required = vars.iter().map(|var| var.name.clone()).collect::<Vec<_>>();
    insert_vars_for(scope, vars, &required).map(|_| ())
}

pub(super) fn insert_vars_for(
    scope: &mut Scope<'_>,
    vars: &[compiled::Var],
    required: &[String],
) -> Result<Vec<String>, Error> {
    let var_names = vars
        .iter()
        .map(|var| var.name.as_str())
        .collect::<HashSet<_>>();
    let by_name = vars
        .iter()
        .map(|var| (var.name.as_str(), var))
        .collect::<HashMap<_, _>>();
    let mut needed = required
        .iter()
        .filter(|name| var_names.contains(name.as_str()))
        .cloned()
        .collect::<HashSet<_>>();

    for var in vars.iter().rev() {
        if !needed.contains(&var.name) {
            continue;
        }
        for reference in crate::expression::references(&var.value) {
            if by_name.contains_key(reference.as_str()) {
                needed.insert(reference);
            }
        }
    }

    let mut inserted = Vec::new();
    for var in vars {
        if !needed.contains(&var.name) {
            continue;
        }
        let value = evaluate(&var.value, scope)
            .map_err(|error| error.with_path(format!("vars.{}", var.name)))?;
        scope.insert(var.name.clone(), value);
        inserted.push(var.name.clone());
    }
    Ok(inserted)
}

pub(super) fn condition_vars(
    condition: &compiled::Condition,
    vars: &[compiled::Var],
) -> Vec<String> {
    let var_names = vars
        .iter()
        .map(|var| var.name.as_str())
        .collect::<HashSet<_>>();
    condition
        .predicates
        .iter()
        .flat_map(|predicate| match predicate {
            compiled::Predicate::Alpha(expr) | compiled::Predicate::Join(expr) => {
                crate::expression::references(expr)
            }
        })
        .filter(|reference| var_names.contains(reference.as_str()))
        .collect()
}
