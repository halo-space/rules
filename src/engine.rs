use std::collections::HashSet;
use std::sync::Arc;

use serde_json::Value;

use crate::compiler;
use crate::error::{Error, ErrorCode};
use crate::model::{Fact, Output, Plan};
use crate::runtime;

#[derive(Debug, Clone)]
pub struct Engine {
    plan: Arc<Plan>,
}

impl Engine {
    /// Builds an engine from JSON Rule IR.
    ///
    /// # Errors
    ///
    /// Returns an error when the input is not valid JSON Rule IR or when basic
    /// validation fails.
    pub fn from_json(input: impl AsRef<str>) -> Result<Self, Error> {
        let plan = compiler::from_json(input.as_ref())?;

        Ok(Self {
            plan: Arc::new(plan),
        })
    }

    /// Executes this engine with facts.
    ///
    /// # Errors
    ///
    /// Returns an error when facts cannot be converted into the runtime fact
    /// representation or runtime execution fails.
    pub fn execute(&self, facts: impl IntoFacts) -> Result<Output, Error> {
        let facts = facts.into_facts()?;
        validate_facts(&facts)?;
        let ctx = runtime::Context::new(facts);
        let hits = runtime::match_rules(self.plan.rules(), ctx.facts())?;
        let hits = runtime::apply(hits, self.plan.hit_policy())?;
        let ctx = runtime::execute(self.plan.rules(), &hits, ctx)?;

        Ok(ctx.into_output(
            self.plan.id().to_owned(),
            self.plan.version().map(ToOwned::to_owned),
        ))
    }
}

fn validate_facts(facts: &[Fact]) -> Result<(), Error> {
    let mut identities = HashSet::new();
    for fact in facts {
        if fact.fact_type.trim().is_empty() {
            return Err(Error::new(ErrorCode::FactInvalid, "fact type is empty"));
        }
        if fact.id.trim().is_empty() {
            return Err(Error::new(ErrorCode::FactInvalid, "fact id is empty"));
        }
        if !fact.data.is_object() {
            return Err(Error::new(
                ErrorCode::FactInvalid,
                format!(
                    "fact `{}` data must be a JSON object, found {}",
                    fact.id,
                    json_type_name(&fact.data),
                ),
            ));
        }
        if !identities.insert((fact.fact_type.as_str(), fact.id.as_str())) {
            return Err(Error::new(
                ErrorCode::FactDuplicatedId,
                format!("duplicated fact identity: {}:{}", fact.fact_type, fact.id),
            ));
        }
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

/// Builds an engine from JSON Rule IR and executes it once.
///
/// # Errors
///
/// Returns an error when engine construction or execution fails.
pub fn evaluate(input: impl AsRef<str>, facts: impl IntoFacts) -> Result<Output, Error> {
    Engine::from_json(input)?.execute(facts)
}

pub trait IntoFacts {
    /// Converts the input into runtime facts.
    ///
    /// # Errors
    ///
    /// Returns an error when the input cannot be represented as valid facts.
    fn into_facts(self) -> Result<Vec<Fact>, Error>;
}

impl IntoFacts for Vec<Fact> {
    fn into_facts(self) -> Result<Vec<Fact>, Error> {
        Ok(self)
    }
}

impl IntoFacts for Fact {
    fn into_facts(self) -> Result<Vec<Fact>, Error> {
        Ok(vec![self])
    }
}
