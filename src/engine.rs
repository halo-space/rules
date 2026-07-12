use std::sync::Arc;

use crate::cache::Cache;
use crate::compiler;
use crate::error::Error;
use crate::limits::{Limits, resource_limit_error};
use crate::model::{Decision, Fact, Plan};
use crate::runtime;

#[derive(Debug, Clone)]
pub struct Engine {
    plan: Arc<Plan>,
    limits: Limits,
}

impl Engine {
    /// Builds an engine from JSON Rule IR.
    ///
    /// # Errors
    ///
    /// Returns an error when the input is not valid JSON Rule IR or when basic
    /// validation fails.
    pub fn from_json(input: impl AsRef<str>) -> Result<Self, Error> {
        Self::from_json_with_limits(input, Limits::default())
    }

    /// Builds an engine from JSON Rule IR with explicit resource limits.
    ///
    /// # Errors
    ///
    /// Returns an error when the input is invalid, compilation fails, or a
    /// compilation resource limit is exceeded.
    pub fn from_json_with_limits(input: impl AsRef<str>, limits: Limits) -> Result<Self, Error> {
        let plan = compiler::from_json(input.as_ref(), &limits)?;

        Ok(Self::from_plan(Arc::new(plan), limits))
    }

    /// Builds an engine from JSON Rule IR and reuses a cached Plan when present.
    ///
    /// # Errors
    ///
    /// Returns an error when the input is invalid or compilation fails.
    pub fn from_json_cached(input: impl AsRef<str>, cache: &Cache) -> Result<Self, Error> {
        Self::from_json_cached_with_limits(input, cache, Limits::default())
    }

    /// Builds an engine with explicit limits and reuses a cached Plan when present.
    ///
    /// # Errors
    ///
    /// Returns an error when the input is invalid, compilation fails, or a
    /// compilation resource limit is exceeded.
    pub fn from_json_cached_with_limits(
        input: impl AsRef<str>,
        cache: &Cache,
        limits: Limits,
    ) -> Result<Self, Error> {
        let value = compiler::parse_json(input.as_ref())?;
        let key = Cache::build_key(&value, limits.compilation());
        if let Some(plan) = cache.get(&key) {
            return Ok(Self::from_plan(plan, limits));
        }

        let plan = Arc::new(compiler::from_value(value, &limits)?);
        Ok(Self::from_plan(cache.insert_or_get(key, plan), limits))
    }

    /// Executes this engine with facts.
    ///
    /// # Errors
    ///
    /// Returns an error when facts cannot be converted into the runtime fact
    /// representation or runtime execution fails.
    pub fn execute(&self, facts: impl IntoFacts) -> Result<Decision, Error> {
        let facts = facts.into_facts()?;
        if facts.len() > self.limits.max_facts {
            return Err(resource_limit_error(
                "facts",
                self.limits.max_facts,
                facts.len(),
            ));
        }
        runtime::validate_facts(&facts)?;
        let ctx = runtime::Context::new(facts);
        let hits = runtime::match_rules(self.plan.rules(), ctx.memory(), &self.limits)?;
        let hits = runtime::apply_policy(hits, self.plan.hit_policy())?;
        let ctx = runtime::execute_hits(self.plan.rules(), &hits, ctx)?;

        Ok(ctx.into_decision(
            self.plan.id().to_owned(),
            self.plan.version().map(ToOwned::to_owned),
        ))
    }

    fn from_plan(plan: Arc<Plan>, limits: Limits) -> Self {
        Self { plan, limits }
    }
}

/// Builds an engine from JSON Rule IR and executes it once.
///
/// # Errors
///
/// Returns an error when engine construction or execution fails.
pub fn evaluate(input: impl AsRef<str>, facts: impl IntoFacts) -> Result<Decision, Error> {
    Engine::from_json(input)?.execute(facts)
}

/// Builds an engine with explicit limits and executes it once.
///
/// # Errors
///
/// Returns an error when engine construction or execution fails, including
/// when a configured resource limit is exceeded.
pub fn evaluate_with_limits(
    input: impl AsRef<str>,
    facts: impl IntoFacts,
    limits: Limits,
) -> Result<Decision, Error> {
    Engine::from_json_with_limits(input, limits)?.execute(facts)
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
