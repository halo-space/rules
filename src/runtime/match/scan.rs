use std::collections::HashMap;

use serde_json::Value;

use crate::error::Error;
use crate::explain;
use crate::limits::Limits;
use crate::model::{compiled, compiled::Predicate};
use crate::runtime::Context;

use super::super::condition;
use super::super::hit::{Bindings, Hit};
use super::super::memory::{FactHandle, Memory};
use super::budget::{Budget, reserve_bounded};

mod alpha;
mod join;
#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Stats {
    pub(crate) visits: usize,
    pub(crate) bindings: usize,
}

struct Stage<'a> {
    pattern: &'a compiled::Pattern,
    bindings: &'a [Bindings],
    candidates: &'a [FactHandle],
    memory: &'a Memory,
    max_bindings: usize,
    payloads: &'a HashMap<String, Value>,
    vars: &'a [compiled::Var],
    budget: &'a crate::expression::Budget,
}

impl Stage<'_> {
    fn bind(&self, prefix: &Bindings, handle: FactHandle) -> Bindings {
        let mut result = prefix.clone();
        result.insert(self.pattern.binding.clone(), handle);
        result
    }

    fn run(&self, budget: &mut Budget) -> Result<Vec<Bindings>, Error> {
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

pub(crate) fn r#match<'a>(
    rules: &'a [compiled::Rule],
    ctx: &Context<'_>,
    limits: &Limits,
    mut trace: Option<&mut explain::Trace<'a>>,
) -> Result<(Vec<Hit>, Stats), Error> {
    let mut hits = Vec::new();
    let mut budget = Budget::new(limits.max_visits);

    for (rule_index, rule) in rules.iter().enumerate() {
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

        for (binding_sequence, bindings) in rule_bindings.into_iter().enumerate() {
            hits.push(Hit {
                rule_index,
                rule_id: rule.id.clone(),
                rank: rule.rank,
                sequence: rule.sequence,
                binding_sequence,
                bindings,
            });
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
) -> Result<Vec<Bindings>, Error> {
    let memory = &ctx.memory;
    let mut bindings = vec![Bindings::new()];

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
            vars: &rule.vars,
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
                condition::locate(error, rule.sequence, index)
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
    Ok(bindings)
}
