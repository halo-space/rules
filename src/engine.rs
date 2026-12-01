use std::sync::Arc;

use crate::cache::Cache;
use crate::compiler;
use crate::error::{Error, ErrorCode};
use crate::limits::{Limits, resource_limit_error};
use crate::model::{Decision, Fact, Plan};
use crate::observer::Observer;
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
        let input = input.as_ref();
        if input.len() > limits.max_rule_bytes {
            return Err(crate::limits::resource_limit_error(
                "rule bytes",
                limits.max_rule_bytes,
                input.len(),
            ));
        }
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
        if input.len() > limits.max_rule_bytes {
            return Err(crate::limits::resource_limit_error(
                "rule bytes",
                limits.max_rule_bytes,
                input.len(),
            ));
        }
        let value = compiler::parse_json(input)?;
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
        self.execute_inner(facts, None)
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
        self.execute_inner(facts, Some(observer))
    }

    fn execute_inner(
        &self,
        facts: impl IntoFacts,
        mut observer: Option<&mut dyn Observer>,
    ) -> Result<Decision, Error> {
        let facts = facts.into_facts()?;
        if facts.len() > self.limits.max_facts {
            return Err(resource_limit_error(
                "facts",
                self.limits.max_facts,
                facts.len(),
            ));
        }
        runtime::validate_facts(&facts)?;
        for fact in &facts {
            runtime::validate_fact_bytes(fact, self.limits.max_fact_bytes)?;
        }
        if let Some(observer) = observer.as_deref_mut() {
            observer.on_start(self.plan.id(), facts.len());
        }
        let payloads = runtime::evaluate_payloads(self.plan.payloads())
            .inspect_err(|error| notify_error(&mut observer, error))?;
        let mut ctx = runtime::Context::new(facts, self.limits, payloads);
        let (hits, matcher_stats) = runtime::match_rules_with_payloads(
            self.plan.rules(),
            ctx.memory(),
            &self.limits,
            ctx.payloads(),
        )
        .inspect_err(|error| notify_error(&mut observer, error))?;
        ctx.set_match_stats(
            self.plan.rules().len(),
            self.plan.rules().iter().map(|rule| rule.when.len()).sum(),
            hits.len(),
            matcher_stats.candidate_visits,
            matcher_stats.bindings_produced,
        );
        let hits = runtime::apply_policy(hits, self.plan.hit_policy())
            .inspect_err(|error| notify_error(&mut observer, error))?;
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
        let decision = ctx.into_decision(
            self.plan.id().to_owned(),
            self.plan.version().map(ToOwned::to_owned),
        );
        let bytes = serde_json::to_vec(&decision)
            .map_err(|error| {
                Error::new(
                    ErrorCode::InvalidFact,
                    format!("failed to encode decision: {error}"),
                )
            })
            .inspect_err(|error| notify_error(&mut observer, error))?
            .len();
        if bytes > self.limits.max_decision_bytes {
            let error = crate::limits::resource_limit_error(
                "decision bytes",
                self.limits.max_decision_bytes,
                bytes,
            );
            notify_error(&mut observer, &error);
            return Err(error);
        }
        if let Some(observer) = observer {
            observer.on_complete(&decision.stats);
        }
        Ok(decision)
    }

    fn from_plan(plan: Arc<Plan>, limits: Limits) -> Self {
        Self { plan, limits }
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
