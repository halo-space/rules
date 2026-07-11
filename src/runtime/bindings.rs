use std::collections::BTreeMap;

use crate::error::{Error, ErrorCode};
use crate::expression::Scope;
use crate::model::{FactRef, Matched};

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

pub(super) fn scope<'a>(hit: &Hit, memory: &'a Memory) -> Result<Scope<'a>, Error> {
    let mut scope = Scope::new();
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
    Ok(scope)
}
