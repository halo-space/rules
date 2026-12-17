use crate::error::{Error, Phase};
use crate::limits::resource_limit_error;
use crate::model::Decision;
use crate::observer::Observer;
use crate::{explain, runtime};

use super::{Engine, IntoFacts};

impl Engine {
    /// Executes this engine with facts.
    ///
    /// # Errors
    ///
    /// Returns an error when facts cannot be converted into the runtime fact
    /// representation or runtime execution fails.
    pub fn execute(&self, facts: impl IntoFacts) -> Result<Decision, Error> {
        self.execute_inner(facts, None, None)
    }

    /// Executes this engine and emits synchronous lifecycle callbacks.
    ///
    /// # Errors
    ///
    /// Returns an error when facts, matching, actions, or output limits fail.
    pub fn execute_with_observer(
        &self,
        facts: impl IntoFacts,
        observer: &mut impl Observer,
    ) -> Result<Decision, Error> {
        self.execute_inner(facts, Some(observer), None)
    }

    /// Executes once, recording the reached patterns and policy selection.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::execute`] without a partial report.
    pub fn explain(&self, facts: impl IntoFacts) -> Result<explain::Report<'_>, Error> {
        let mut trace = explain::Trace::new(&self.plan);
        let decision = self.execute_inner(facts, None, Some(&mut trace))?;
        Ok(trace.finish(decision))
    }

    fn execute_inner<'a>(
        &'a self,
        facts: impl IntoFacts,
        mut observer: Option<&mut dyn Observer>,
        mut trace: Option<&mut explain::Trace<'a>>,
    ) -> Result<Decision, Error> {
        let facts = facts
            .into_facts()
            .map_err(|error| error.at(Phase::Fact, "facts"))?;
        if facts.len() > self.limits.max_facts {
            return Err(resource_limit_error(
                "facts",
                self.limits.max_facts,
                facts.len(),
            ));
        }
        runtime::validate_facts(&facts)?;
        for (index, fact) in facts.iter().enumerate() {
            runtime::validate_fact_bytes(fact, self.limits.max_fact_bytes)
                .map_err(|error| error.at(Phase::Fact, format!("facts[{index}].data")))?;
        }
        if let Some(observer) = observer.as_deref_mut() {
            observer.on_start(self.plan.id(), facts.len());
        }
        let mut ctx = runtime::Context::new(
            facts,
            self.limits,
            std::sync::Arc::clone(self.plan.payloads()),
        );
        let (hits, match_stats) =
            runtime::r#match(self.plan.rules(), &ctx, &self.limits, trace.as_deref_mut())
                .inspect_err(|error| notify_error(&mut observer, error))?;
        ctx.set_match_stats(
            self.plan.rules().len(),
            self.plan.rules().iter().map(|rule| rule.when.len()).sum(),
            hits.len(),
            match_stats.visits,
            match_stats.bindings,
        );
        let hits = runtime::apply_policy(hits, self.plan.policy())
            .inspect_err(|error| notify_error(&mut observer, error))?;
        if let Some(trace) = trace {
            trace.select(hits.iter().map(|hit| hit.sequence));
        }
        if let Some(observer) = observer.as_deref_mut() {
            for hit in &hits {
                observer.on_hit(&hit.rule_id);
            }
        }
        let execution = match observer.as_deref_mut() {
            Some(observer) => runtime::execute_hits(self.plan.rules(), &hits, ctx, Some(observer)),
            None => runtime::execute_hits(self.plan.rules(), &hits, ctx, None),
        };
        let ctx = match execution {
            Ok(ctx) => ctx,
            Err(error) => {
                notify_error(&mut observer, &error);
                return Err(error);
            }
        };
        let decision = ctx
            .into_decision(
                self.plan.id().to_owned(),
                self.plan.version().map(ToOwned::to_owned),
            )
            .inspect_err(|error| notify_error(&mut observer, error))?;
        if let Some(observer) = observer {
            observer.on_complete(&decision.stats);
        }
        Ok(decision)
    }
}

fn notify_error(observer: &mut Option<&mut dyn Observer>, error: &Error) {
    if let Some(observer) = observer.as_deref_mut() {
        observer.on_error(error);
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
    limits: crate::Limits,
) -> Result<Decision, Error> {
    Engine::from_json_with_limits(input, limits)?.execute(facts)
}
