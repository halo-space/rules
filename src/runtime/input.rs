use std::collections::HashSet;

use serde_json::Value;

use crate::Fact;
use crate::error::{Code, Error, Phase};
use crate::size::Budget;

pub(crate) fn validate_input(facts: &[Fact], limits: &crate::Limits) -> Result<(), Error> {
    if facts.len() > limits.max_facts {
        return Err(crate::limits::resource_limit_error(
            "facts",
            limits.max_facts,
            facts.len(),
        ));
    }
    validate_facts(facts)?;
    let mut total = Budget::new("input bytes", limits.max_input_bytes);
    total
        .array(facts.len())
        .map_err(|error| error.at(Phase::Fact, "facts"))?;
    for (index, fact) in facts.iter().enumerate() {
        validate_fact_bytes(fact, limits.max_fact_bytes)
            .map_err(|error| error.at(Phase::Fact, format!("facts[{index}].data")))?;
        total
            .charge(fact)
            .map_err(|error| error.at(Phase::Fact, format!("facts[{index}]")))?;
    }
    Ok(())
}

pub(crate) fn validate_facts(facts: &[Fact]) -> Result<(), Error> {
    let mut identities = HashSet::new();
    for (index, fact) in facts.iter().enumerate() {
        validate(fact, |field| format!("facts[{index}].{field}"))?;
        if !identities.insert((fact.fact_type.as_str(), fact.id.as_str())) {
            return Err(Error::new(
                Code::DuplicateFactId,
                format!("duplicate fact identity: {}:{}", fact.fact_type, fact.id),
            )
            .at(Phase::Fact, format!("facts[{index}].id")));
        }
    }
    Ok(())
}

#[cfg(any(test, feature = "internal-bench"))]
pub(crate) fn validate_fact(fact: &Fact) -> Result<(), Error> {
    validate(fact, |field| format!("fact.{field}"))
}

fn validate(fact: &Fact, path: impl Fn(&str) -> String) -> Result<(), Error> {
    if fact.fact_type.trim().is_empty() {
        return Err(
            Error::new(Code::InvalidFact, "fact type is empty").at(Phase::Fact, path("type"))
        );
    }
    if fact.id.trim().is_empty() {
        return Err(Error::new(Code::InvalidFact, "fact id is empty").at(Phase::Fact, path("id")));
    }
    if !fact.data.is_object() {
        return Err(Error::new(
            Code::InvalidFact,
            format!(
                "fact `{}` data must be a JSON object, found {}",
                fact.id,
                json_type_name(&fact.data)
            ),
        )
        .at(Phase::Fact, path("data")));
    }
    Ok(())
}

pub(crate) fn validate_fact_bytes(fact: &Fact, maximum: usize) -> Result<(), Error> {
    Budget::new("fact bytes", maximum).charge(&fact.data)
}

fn json_type_name(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}
