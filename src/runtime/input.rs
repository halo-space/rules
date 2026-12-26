use std::collections::HashSet;

use serde_json::Value;

use crate::Error;
use crate::Fact;
use crate::error::{Code, Phase};
use crate::size::Budget;

pub(crate) fn validate_input(facts: &[Fact], limits: &crate::limits::Run) -> Result<(), Error> {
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
        Budget::new("fact bytes", limits.max_fact_bytes)
            .charge(&fact.data)
            .map_err(|error| error.at(Phase::Fact, format!("facts[{index}].data")))?;
        total
            .charge(fact)
            .map_err(|error| error.at(Phase::Fact, format!("facts[{index}]")))?;
    }
    Ok(())
}

fn validate_facts(facts: &[Fact]) -> Result<(), Error> {
    let mut identities = HashSet::new();
    for (index, fact) in facts.iter().enumerate() {
        validate(fact, index)?;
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

fn validate(fact: &Fact, index: usize) -> Result<(), Error> {
    if fact.fact_type.trim().is_empty() {
        return Err(Error::new(Code::InvalidFact, "fact type is empty")
            .at(Phase::Fact, format!("facts[{index}].type")));
    }
    if fact.id.trim().is_empty() {
        return Err(Error::new(Code::InvalidFact, "fact id is empty")
            .at(Phase::Fact, format!("facts[{index}].id")));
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
        .at(Phase::Fact, format!("facts[{index}].data")));
    }
    Ok(())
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
