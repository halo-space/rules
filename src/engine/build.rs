use std::sync::Arc;

use crate::cache::Cache;
use crate::compiler;
use crate::error::Error;
use crate::limits::Limits;
use crate::model::Plan;

use super::Engine;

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
        let input = input.as_ref();
        check_rule_bytes(input, &limits)?;
        let plan = compiler::from_json(input, &limits)?;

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
        let input = input.as_ref();
        check_rule_bytes(input, &limits)?;
        let value = compiler::parse_json(input)?;
        let key = Cache::build_key(&value, limits.compilation());
        if let Some(plan) = cache.get(&key) {
            return Ok(Self::from_plan(plan, limits));
        }

        let plan = Arc::new(compiler::from_value(value, &limits)?);
        Ok(Self::from_plan(cache.insert_or_get(key, plan), limits))
    }

    fn from_plan(plan: Arc<Plan>, limits: Limits) -> Self {
        Self { plan, limits }
    }
}

fn check_rule_bytes(input: &str, limits: &Limits) -> Result<(), Error> {
    if input.len() > limits.max_rule_bytes {
        return Err(crate::limits::resource_limit_error(
            "rule bytes",
            limits.max_rule_bytes,
            input.len(),
        ));
    }
    Ok(())
}
