use std::collections::HashSet;

use serde_json::Value;

use crate::error::{Code, Phase};
use crate::fact::Input;
use crate::json::depth;
use crate::limits::Run;
use crate::size::Budget;
use crate::{Error, Fact};

pub(crate) fn admit(input: impl Input, limits: &Run) -> Result<Vec<Fact>, Error> {
    let facts = input
        .into_facts()
        .map_err(|error| error.at(Phase::Fact, "facts"))?;
    check(&facts, limits)?;
    Ok(facts)
}

pub(crate) fn check(facts: &[Fact], limits: &Run) -> Result<(), Error> {
    if facts.len() > limits.max_facts {
        return Err(
            crate::limits::resource_limit_error("facts", limits.max_facts, facts.len())
                .at(Phase::Fact, format!("facts[{}]", limits.max_facts)),
        );
    }
    validate_facts(facts)?;
    let mut total = Budget::new("input bytes", limits.max_input_bytes);
    total
        .array(facts.len())
        .map_err(|error| error.at(Phase::Fact, "facts"))?;
    for (index, fact) in facts.iter().enumerate() {
        depth::check(&fact.data, 0, depth::MAX, "fact depth")
            .and_then(|()| Budget::new("fact bytes", limits.max_fact_bytes).charge(&fact.data))
            .map_err(|error| error.at(Phase::Fact, format!("facts[{index}].data")))?;
        total
            .charge(fact)
            .map_err(|error| error.at(Phase::Fact, format!("facts[{index}]")))?;
    }
    Ok(())
}

fn validate_facts(facts: &[Fact]) -> Result<(), Error> {
    if let [fact] = facts {
        return validate(fact, 0);
    }
    let mut seen = HashSet::new();
    for (index, fact) in facts.iter().enumerate() {
        validate(fact, index)?;
        if !seen.insert((fact.fact_type.as_str(), fact.id.as_str())) {
            return Err(Error::new(
                Code::DuplicateFactId,
                format!(
                    "duplicate fact identity: {}:{}",
                    label(&fact.fact_type),
                    label(&fact.id)
                ),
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
                label(&fact.id),
                json_type_name(&fact.data)
            ),
        )
        .at(Phase::Fact, format!("facts[{index}].data")));
    }
    Ok(())
}

// Admission errors precede input byte checks. Bound each field before formatting.
fn label(value: &str) -> &str {
    const MAX_BYTES: usize = 64;
    if value.len() > MAX_BYTES {
        "<omitted>"
    } else {
        value
    }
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
