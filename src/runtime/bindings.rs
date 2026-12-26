use std::collections::{BTreeMap, HashMap};

use serde_json::Value;

use crate::error::Code;
use crate::expression::Scope;
use crate::model::{FactRef, Matched, compiled};
use crate::{Error, Fact};

use super::hit::{Bindings, Hit};
use super::memory::{FactHandle, Memory};

fn resolve<'a>(memory: &'a Memory, binding: &str, handle: FactHandle) -> Result<&'a Fact, Error> {
    memory.fact(handle).ok_or_else(|| {
        Error::new(
            Code::InvalidFact,
            format!("Hit binding `{binding}` references an unknown FactHandle"),
        )
    })
}

pub(super) fn matched(hit: &Hit<'_>, memory: &Memory) -> Result<Matched, Error> {
    Ok(Matched {
        rule_id: hit.rule.id.clone(),
        bindings: facts(hit, memory)?,
    })
}

pub(super) fn facts(hit: &Hit<'_>, memory: &Memory) -> Result<BTreeMap<String, FactRef>, Error> {
    let mut facts = BTreeMap::new();
    hit.bindings.visit(|binding, handle| {
        let fact = resolve(memory, binding, handle)
            .map_err(|error| error.with_rule_id(hit.rule.id.clone()))?;
        facts.insert(
            binding.to_owned(),
            FactRef {
                fact_type: fact.fact_type.clone(),
                id: fact.id.clone(),
            },
        );
        Ok(())
    })?;
    Ok(facts)
}

pub(super) fn scope<'a>(
    bindings: &Bindings<'a>,
    memory: &'a Memory,
    payloads: &'a HashMap<String, Value>,
    vars: &'a [compiled::Var],
    budget: &'a crate::expression::Budget,
) -> Result<Scope<'a>, Error> {
    let mut scope = Scope::with(payloads, budget);
    bindings.visit(|binding, handle| {
        scope.insert_fact(binding, resolve(memory, binding, handle)?);
        Ok(())
    })?;
    scope.bind_vars(vars);
    Ok(scope)
}
