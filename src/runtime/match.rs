use std::collections::HashMap;

use serde_json::Value;

use crate::Error;
use crate::explain;
use crate::limits::Run;
use crate::model::{compiled, compiled::Predicate};

use super::Context;
use super::hit::{Bindings, Hit};
use super::memory::{FactHandle, Memory};
use budget::{Budget, reserve_bounded};
use failure::Failure;

mod alpha;
mod budget;
mod condition;
mod failure;
mod join;
mod lookup;
#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Stats {
    pub(super) visits: usize,
    pub(super) bindings: usize,
}

struct Stage<'a, 'rule> {
    pattern: &'rule compiled::Pattern,
    bindings: &'a [Bindings<'rule>],
    candidates: &'a [FactHandle],
    memory: &'a Memory,
    max_bindings: usize,
    payloads: &'a HashMap<String, Value>,
    vars: Option<&'a compiled::Vars>,
    budget: &'a crate::expression::Budget,
}

impl<'rule> Stage<'_, 'rule> {
    fn bind(&self, prefix: &Bindings<'rule>, handle: FactHandle) -> Bindings<'rule> {
        let mut result = prefix.clone();
        result.insert(&self.pattern.binding, handle);
        result
    }

    fn run(&self, budget: &mut Budget) -> Result<Vec<Bindings<'rule>>, Failure> {
        if let Some(condition) = &self.pattern.condition
            && condition
                .predicates
                .iter()
                .all(|p| matches!(p, Predicate::Alpha(_)))
        {
            return alpha::run(self, condition, budget);
        }
        join::run(self, budget)
    }
}

pub(super) fn r#match<'a>(
    rules: &'a [compiled::Rule],
    ctx: &Context<'_>,
    limits: &Run,
    mut trace: Option<&mut explain::Trace<'a>>,
) -> Result<(Vec<Hit<'a>>, Stats), Error> {
    let mut hits = Vec::new();
    let mut budget = Budget::new(limits.max_visits);

    for rule in rules {
        if let Some(trace) = &mut trace {
            trace.begin(rule);
        }
        let rule_bindings = match_patterns(
            rule,
            ctx,
            limits.max_bindings,
            &mut budget,
            trace.as_deref_mut(),
        )
        .map_err(|error| error.with_rule_id(rule.id.clone()))?;

        reserve_bounded(&mut hits, rule_bindings.len(), limits.max_hits, "hits")
            .map_err(|error| error.with_rule_id(rule.id.clone()))?;

        // Selection relies on declaration order, then binding generation order.
        for bindings in rule_bindings {
            hits.push(Hit { rule, bindings });
        }
    }

    Ok((
        hits,
        Stats {
            visits: budget.visits,
            bindings: budget.bindings,
        },
    ))
}

fn match_patterns<'a>(
    rule: &'a compiled::Rule,
    ctx: &Context<'_>,
    max_bindings: usize,
    budget: &mut Budget,
    mut trace: Option<&mut explain::Trace<'a>>,
) -> Result<Vec<Bindings<'a>>, Error> {
    let memory = &ctx.memory;
    let mut bindings = vec![Bindings::Empty];

    for (index, pattern) in rule.when.iter().enumerate() {
        let candidates = memory.candidate_handles(&pattern.fact_type);
        let stage = Stage {
            pattern,
            bindings: &bindings,
            candidates,
            memory,
            max_bindings,
            payloads: ctx.payloads,
            budget: &ctx.budget,
            vars: rule.vars.as_deref(),
        };
        let next_bindings = stage
            .run(budget)
            .and_then(|next| {
                budget.record(next.len())?;
                Ok(next)
            })
            .map_err(|error| {
                if let Some(trace) = &mut trace {
                    trace.interrupt(rule.sequence, index, candidates.len());
                }
                error.locate(rule.sequence, index)
            })?;
        if let Some(trace) = &mut trace {
            trace
                .rule(rule.sequence)
                .record(pattern, candidates.len(), next_bindings.len());
        }
        bindings = next_bindings;
        if bindings.is_empty() {
            break;
        }
    }
    if let Some(trace) = trace {
        trace.rule(rule.sequence).hits = bindings.len();
    }
    Ok(bindings)
}
