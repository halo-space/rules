mod action;
mod compile;
mod condition;
mod input;
mod names;
mod normalize;
mod payloads;
mod schema;
mod source;
mod target;
mod template;
mod validation;
mod vars;

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;

use crate::expression::{self, Expr, Functions};
use crate::inspect::Fields;
use crate::json::Source;
use crate::model::Plan;
use crate::{Cache, Engine, Error, Limits};

/// Validates and compiles definitions with host limits, functions and field declarations.
#[derive(Clone, Debug, Default)]
pub struct Compiler {
    limits: Limits,
    functions: Functions,
    fields: HashMap<String, Arc<Fields>>,
}

impl Compiler {
    /// Creates a compiler with the built-in functions and default limits.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Checks definitions with `limits.compile` and gives each engine `limits.run`.
    #[must_use]
    pub fn with_limits(limits: Limits) -> Self {
        Self {
            limits,
            ..Self::default()
        }
    }

    /// Checks references to one fact type's data at compile time.
    /// Repeat for different types. A later declaration replaces the same type.
    /// Other fact types remain dynamic. No declarations are attached to the engine.
    ///
    /// Configured compilers bypass the shared plan cache, even for unrelated rules.
    /// See [`Fields`] for closed and open objects and optional fields.
    #[must_use]
    pub fn with_fields(mut self, fact_type: impl Into<String>, fields: impl Into<Fields>) -> Self {
        self.fields
            .insert(fact_type.into(), Arc::new(fields.into()));
        self
    }

    /// Registers a pure function with a fixed number of JSON arguments.
    ///
    /// Each dotted segment must be an identifier. The host must guarantee
    /// deterministic, bounded work without side effects. The function may
    /// run while preparing payloads, or be skipped by short-circuiting.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid, built-in or previously registered name.
    pub fn register(
        &mut self,
        name: &str,
        arity: usize,
        call: impl Fn(&[Value]) -> Result<Value, String> + Send + Sync + 'static,
    ) -> Result<(), Error> {
        self.functions.register(name, arity, call)
    }

    /// Checks a text or owned JSON definition, including static payload expressions.
    ///
    /// # Errors
    ///
    /// Returns the same first compilation error as [`Self::compile`].
    pub fn validate<'a>(&self, input: impl Into<Source<'a>>) -> Result<(), Error> {
        self.plan(input.into()).map(drop)
    }

    /// Compiles a text or owned JSON definition and binds its functions.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid definitions or exceeded compilation limits.
    pub fn compile<'a>(&self, input: impl Into<Source<'a>>) -> Result<Engine, Error> {
        let plan = self.plan(input.into())?;
        Ok(Engine::from_plan(Arc::new(plan), self.limits.run))
    }

    /// Compiles using a caller-owned plan cache and this compiler's limits.
    ///
    /// Host functions and field declarations bypass the cache entirely.
    /// Neither is part of the shared plan key.
    /// Reuse the returned [`Engine`] for repeated executions.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::compile`]. Failed plans are not cached.
    pub fn compile_cached<'a>(
        &self,
        input: impl Into<Source<'a>>,
        cache: &Cache,
    ) -> Result<Engine, Error> {
        if !self.functions.is_empty() || !self.fields.is_empty() {
            return self.compile(input);
        }
        let document = self.source(input.into())?;
        let plan = cache.resolve(document, self.limits.compile, |value| {
            compile::from_value(value, self)
        })?;
        Ok(Engine::from_plan(plan, self.limits.run))
    }

    pub(crate) fn plan(&self, input: Source<'_>) -> Result<Plan, Error> {
        compile::from_value(self.source(input)?.normalize()?, self)
    }

    fn parse(&self, input: &str) -> Result<Expr, Error> {
        expression::parse(input, &self.limits.compile, &self.functions)
    }
}
