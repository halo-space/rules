use crate::fact::{Check, Input};
use crate::{
    Decision, Error, Observer, explain,
    runtime::{self, Hooks},
};

use super::Engine;

impl Engine {
    /// Checks whether facts can be admitted before rule execution starts.
    ///
    /// Pass `&fact` or `facts.as_slice()` to keep the input for execution.
    /// Borrowed data is never cloned or dropped by the engine. The caller
    /// remains responsible for releasing it, including rejected deep trees.
    ///
    /// Checks count, shape and duplicate identities before depth and
    /// byte budgets. Each `Fact.data` object may contain up to 127 nested
    /// containers, including its root. No rules, functions or actions run.
    ///
    /// # Errors
    ///
    /// Returns an error when the input cannot be converted to valid facts or
    /// violates an input limit.
    pub fn check(&self, facts: impl Check) -> Result<(), Error> {
        facts.preflight(&self.limits)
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
        runtime::run(&self.plan, &self.limits, facts, hooks)
    }
}
