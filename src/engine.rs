use std::sync::Arc;

use serde_json::Value;

use crate::action::Actions;
use crate::compiler;
use crate::error::Error;
use crate::model::{Fact, Output, Plan};
use crate::runtime;

#[derive(Debug, Clone)]
pub struct Engine {
    plan: Arc<Plan>,
    actions: Actions,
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
            actions: Actions::default(),
        })
    }

    /// Registers a synchronous action handler for `invoke`.
    #[must_use]
    pub fn action<F>(mut self, name: impl Into<String>, handler: F) -> Self
    where
        F: Fn(&Value) -> Result<Value, Error> + Send + Sync + 'static,
    {
        self.actions.insert(name, handler);
        self
    }

    /// Executes this engine with facts.
    ///
    /// # Errors
    ///
    /// Returns an error when facts cannot be converted into the runtime fact
    /// representation.
    pub fn execute(&self, facts: impl IntoFacts) -> Result<Output, Error> {
        let facts = facts.into_facts()?;
        let ctx = runtime::Context::new(facts);
        let hits = runtime::match_rules(self.plan.compiled(), ctx.facts())?;
        let hits = runtime::apply(hits, self.plan.compiled().hit_policy.as_str())?;
        let ctx = runtime::execute(self.plan.compiled(), &hits, ctx, &self.actions)?;

        Ok(ctx.into_output(
            self.plan.id().to_owned(),
            self.plan.version().map(ToOwned::to_owned),
        ))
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
