use std::sync::Arc;

use serde_json::Value;

use crate::cache::Cache;
use crate::compiler::{self, Compiler};
use crate::error::Error;
use crate::limits::Limits;
use crate::model::Plan;

use super::Engine;

impl Engine {
    /// Validates a definition with built-in functions and default limits.
    ///
    /// # Errors
    ///
    /// Returns the same first compilation error as [`Self::from_json`].
    pub fn validate(input: impl AsRef<str>) -> Result<(), Error> {
        Compiler::new().validate(input)
    }

    /// Validates an owned JSON definition with built-in functions and default
    /// limits without retaining an engine.
    ///
    /// # Errors
    ///
    /// Returns the same first compilation error as [`Self::from_value`].
    pub fn validate_value(value: Value) -> Result<(), Error> {
        Compiler::new().validate_value(value)
    }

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
        Compiler::with_limits(limits).compile(input)
    }

    /// Compiles an owned JSON definition using the default limits.
    /// Use [`Self::from_json`] when duplicate source keys must be rejected.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid or oversized definition.
    pub fn from_value(value: Value) -> Result<Self, Error> {
        Compiler::new().compile_value(value)
    }

    /// Compiles an owned definition, measuring its compact JSON bytes.
    ///
    /// # Errors
    ///
    /// Returns an error if validation, compilation or a resource check fails.
    pub fn from_value_with_limits(value: Value, limits: Limits) -> Result<Self, Error> {
        Compiler::with_limits(limits).compile_value(value)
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
        let compiler = Compiler::with_limits(limits);
        let value = compiler.decode(input.as_ref())?;
        let key = Cache::build_key(&value, limits.compilation());
        if let Some(plan) = cache.get(&key) {
            return Ok(Self::from_plan(plan, limits));
        }

        let plan = Arc::new(compiler::from_value(value, &compiler)?);
        Ok(Self::from_plan(cache.insert_or_get(key, plan), limits))
    }

    pub(crate) fn from_plan(plan: Arc<Plan>, limits: Limits) -> Self {
        Self { plan, limits }
    }
}
