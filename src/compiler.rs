mod action;
mod compile;
mod condition;
mod input;
mod names;
mod normalize;
mod payloads;
mod target;
mod template;
mod validation;
mod vars;

#[cfg(test)]
mod tests;

pub(crate) use compile::from_value;

use std::sync::Arc;

use serde_json::Value;

use crate::expression::{self, Expr, Functions};
use crate::model::Plan;
use crate::{Engine, Error, Limits};

/// Builds independent engines with a local set of trusted pure functions.
#[derive(Clone, Debug, Default)]
pub struct Compiler {
    limits: Limits,
    functions: Functions,
}

impl Compiler {
    /// Creates a compiler with the built-in functions and default limits.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a compiler with explicit compilation and execution limits.
    #[must_use]
    pub fn with_limits(limits: Limits) -> Self {
        Self {
            limits,
            functions: Functions::default(),
        }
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

    /// Checks the complete definition, including static payload expressions.
    ///
    /// # Errors
    ///
    /// Returns the same first compilation error as [`Self::compile`].
    pub fn validate(&self, input: impl AsRef<str>) -> Result<(), Error> {
        self.plan(input.as_ref()).map(drop)
    }

    /// Checks an owned JSON definition, including static payload expressions.
    ///
    /// # Errors
    ///
    /// Returns the same first compilation error as [`Self::compile_value`].
    pub fn validate_value(&self, value: Value) -> Result<(), Error> {
        self.compile_value(value).map(drop)
    }

    /// Compiles a definition and binds the functions it uses into the plan.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid definitions or exceeded compilation limits.
    pub fn compile(&self, input: impl AsRef<str>) -> Result<Engine, Error> {
        let plan = self.plan(input.as_ref())?;
        Ok(Engine::from_plan(Arc::new(plan), self.limits))
    }

    /// Compiles an owned definition with this compiler's limits and functions.
    /// Byte accounting uses compact JSON. Only text retains duplicate keys.
    ///
    /// # Errors
    ///
    /// Returns an error for an invalid or oversized definition.
    pub fn compile_value(&self, value: Value) -> Result<Engine, Error> {
        let budget = crate::size::Budget::new("rule bytes", self.limits.max_rule_bytes);
        let value = crate::json::prepare(value, budget)?;
        let plan = from_value(value, self)?;
        Ok(Engine::from_plan(Arc::new(plan), self.limits))
    }

    pub(crate) fn decode(&self, input: &str) -> Result<Value, Error> {
        if input.len() > self.limits.max_rule_bytes {
            return Err(crate::limits::resource_limit_error(
                "rule bytes",
                self.limits.max_rule_bytes,
                input.len(),
            ));
        }
        compile::parse_json(input)
    }

    fn plan(&self, input: &str) -> Result<Plan, Error> {
        from_value(self.decode(input)?, self)
    }

    fn parse(&self, input: &str) -> Result<Expr, Error> {
        expression::parse(input, &self.limits, &self.functions)
    }
}

#[cfg(any(test, feature = "internal-bench"))]
pub(crate) fn from_json(input: &str, limits: &Limits) -> Result<Plan, Error> {
    Compiler::with_limits(*limits).plan(input)
}
