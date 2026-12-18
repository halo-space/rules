use crate::error::{Error, Phase};
use crate::fact::Input;
use crate::model::Decision;
use crate::observer::Observer;
use crate::{
    explain,
    runtime::{self, Hooks},
};

use super::Engine;

impl Engine {
    /// Executes this engine with facts.
    ///
    /// # Errors
    ///
    /// Returns an error when facts cannot be converted into the runtime fact
    /// representation or runtime execution fails.
    pub fn execute(&self, facts: impl Input) -> Result<Decision, Error> {
        self.run(facts, Hooks::Silent)
    }

    /// Executes this engine and emits synchronous lifecycle callbacks.
    ///
    /// # Errors
    ///
    /// Returns an error when facts, matching, actions, or output limits fail.
    pub fn execute_with_observer(
        &self,
        facts: impl Input,
        observer: &mut impl Observer,
    ) -> Result<Decision, Error> {
        self.run(facts, Hooks::Observe(observer))
    }

    /// Executes once, recording the reached patterns and policy selection.
    ///
    /// # Errors
    ///
    /// Returns the original error and the reached pattern steps, without a decision.
    pub fn explain(&self, facts: impl Input) -> Result<explain::Report<'_>, explain::Failure> {
        let mut trace = explain::Trace::new(&self.plan);
        match self.run(facts, Hooks::Explain(&mut trace)) {
            Ok(decision) => Ok(trace.finish(decision)),
            Err(error) => Err(trace.fail(error)),
        }
    }

    fn run<'a>(&'a self, facts: impl Input, hooks: Hooks<'_, 'a>) -> Result<Decision, Error> {
        let facts = facts
            .into_facts()
            .map_err(|error| error.at(Phase::Fact, "facts"))?;
        runtime::run(&self.plan, &self.limits, facts, hooks)
    }
}

/// Builds an engine from JSON Rule IR and executes it once.
///
/// # Errors
///
/// Returns an error when engine construction or execution fails.
pub fn evaluate(input: impl AsRef<str>, facts: impl Input) -> Result<Decision, Error> {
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
    facts: impl Input,
    limits: crate::Limits,
) -> Result<Decision, Error> {
    Engine::from_json_with_limits(input, limits)?.execute(facts)
}
