use std::collections::HashSet;

use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::limits::resource_limit_error;
use crate::model::Fact;

pub(crate) fn validate_facts(facts: &[Fact]) -> Result<(), Error> {
    let mut identities = HashSet::new();
    for fact in facts {
        validate_fact(fact)?;
        if !identities.insert((fact.fact_type.as_str(), fact.id.as_str())) {
            return Err(Error::new(
                ErrorCode::DuplicateFactId,
                format!("duplicate fact identity: {}:{}", fact.fact_type, fact.id),
            ));
        }
    }
    Ok(())
}

pub(crate) fn validate_fact(fact: &Fact) -> Result<(), Error> {
    if fact.fact_type.trim().is_empty() {
        return Err(Error::new(ErrorCode::InvalidFact, "fact type is empty"));
    }
    if fact.id.trim().is_empty() {
        return Err(Error::new(ErrorCode::InvalidFact, "fact id is empty"));
    }
    if !fact.data.is_object() {
        return Err(Error::new(
            ErrorCode::InvalidFact,
            format!(
                "fact `{}` data must be a JSON object, found {}",
                fact.id,
                json_type_name(&fact.data)
            ),
        ));
    }
    Ok(())
}

pub(crate) fn validate_fact_bytes(fact: &Fact, maximum: usize) -> Result<(), Error> {
    let bytes = serde_json::to_vec(&fact.data)
        .map_err(|error| {
            Error::new(
                ErrorCode::InvalidFact,
                format!("failed to encode fact data: {error}"),
            )
        })?
        .len();
    if bytes > maximum {
        return Err(resource_limit_error("fact bytes", maximum, bytes));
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
