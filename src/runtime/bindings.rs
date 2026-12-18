use std::collections::{BTreeMap, HashMap};

use serde_json::Value;

use crate::error::{Code, Error};
use crate::expression::Scope;
use crate::model::{FactRef, Matched, compiled};

use super::hit::{Bindings, Hit};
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
                    Code::InvalidFact,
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
    bindings: &'a Bindings,
    memory: &'a Memory,
    payloads: &'a HashMap<String, Value>,
    vars: &'a [compiled::Var],
    budget: &'a crate::expression::Budget,
) -> Result<Scope<'a>, Error> {
    let mut scope = Scope::with(payloads, budget);
    for (binding, handle) in bindings {
        let fact = memory.fact(*handle).ok_or_else(|| {
            Error::new(
                Code::InvalidFact,
                format!("Hit binding `{binding}` references an unknown FactHandle"),
            )
        })?;
        scope.insert_fact(binding, fact);
    }
    scope.bind_vars(vars);
    Ok(scope)
}
