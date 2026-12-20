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
    /// Checks whether facts can be admitted before rule execution starts.
    ///
    /// This validates fact shape, identity, count, per-fact bytes and total
    /// input bytes. It does not match rules, call functions or execute actions.
    ///
    /// # Errors
    ///
    /// Returns an error when the input cannot be converted to valid facts or
    /// violates an input limit.
    pub fn check(&self, facts: impl Input) -> Result<(), Error> {
        let facts = facts
            .into_facts()
            .map_err(|error| error.at(Phase::Fact, "facts"))?;
        crate::runtime::validate_input(&facts, &self.limits)
    }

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
