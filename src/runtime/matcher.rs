use std::collections::HashMap;

use crate::error::Error;
use crate::expression::{Expr, Scope};
use crate::limits::Limits;
use crate::model::{
    Cardinality, compiled,
    compiled::{Condition, Predicate},
};

mod budget;
mod lookup;

#[cfg(test)]
mod tests;

use budget::{MatchBudget, expanded_count, push_bounded, reserve_bounded};
use lookup::JoinLookup;

use super::condition;
use super::hit::{Bindings, Hit};
use super::memory::{FactHandle, Memory};

type AlphaCache = HashMap<(usize, FactHandle), Result<bool, Error>>;

struct PatternContext<'a> {
    condition: Option<&'a Condition>,
    bindings: &'a [Bindings],
    candidate_handles: &'a [FactHandle],
    memory: &'a Memory,
    max_bindings: usize,
}

#[derive(Clone, Copy)]
enum Quantifier {
    Exists,
    Not,
}

pub(crate) fn match_rules(
    rules: &[compiled::Rule],
    memory: &Memory,
    limits: &Limits,
) -> Result<Vec<Hit>, Error> {
    let mut hits = Vec::new();
    let mut budget = MatchBudget::new(limits.max_candidate_visits);

    for (rule_index, rule) in rules.iter().enumerate() {
        let bindings = match_patterns(&rule.when, memory, limits.max_bindings, &mut budget)
            .map_err(|error| error.with_rule_id(rule.id.clone()))?;

        reserve_bounded(&mut hits, bindings.len(), limits.max_hits, "hits")
            .map_err(|error| error.with_rule_id(rule.id.clone()))?;

        for (binding_sequence, bindings) in bindings.into_iter().enumerate() {
            hits.push(Hit {
                rule_index,
                rule_id: rule.id.clone(),
                salience: rule.salience,
                sequence: rule.sequence,
                binding_sequence,
                bindings,
            });
        }
    }

    Ok(hits)
}

fn match_patterns(
    patterns: &[compiled::Pattern],
    memory: &Memory,
    max_bindings: usize,
    budget: &mut MatchBudget,
) -> Result<Vec<Bindings>, Error> {
    let mut bindings = vec![Bindings::new()];

    for pattern in patterns {
        let candidate_handles = memory.candidate_handles(&pattern.fact_type);
        let condition = pattern.condition.as_ref();
        let context = PatternContext {
            condition,
            bindings: &bindings,
            candidate_handles,
            memory,
            max_bindings,
        };
        let next_bindings = match condition {
            Some(condition) if alpha_only(condition) => {
                match_alpha(pattern, condition, &context, budget)?
            }
            condition => {
                let mut alpha_cache = AlphaCache::new();
                let lookup = if pattern.cardinality == Cardinality::One
                    && let Some(descriptors) = condition
                        .map(|condition| condition.lookups.as_slice())
                        .filter(|descriptors| !descriptors.is_empty())
                {
                    JoinLookup::build(descriptors, candidate_handles, memory, budget)?
                } else {
                    None
                };

                match pattern.cardinality {
                    Cardinality::One => {
                        match_one(pattern, &context, lookup.as_ref(), &mut alpha_cache, budget)?
                    }
                    Cardinality::Exists => match_quantified(
                        pattern,
                        &context,
                        Quantifier::Exists,
                        &mut alpha_cache,
                        budget,
                    )?,
                    Cardinality::Not => match_quantified(
                        pattern,
                        &context,
                        Quantifier::Not,
                        &mut alpha_cache,
                        budget,
                    )?,
                }
            }
        };

        bindings = next_bindings;
        if bindings.is_empty() {
            break;
        }
    }

    Ok(bindings)
}

fn alpha_only(condition: &Condition) -> bool {
    condition
        .predicates
        .iter()
        .all(|predicate| matches!(predicate, Predicate::Alpha(_)))
}

fn match_alpha(
    pattern: &compiled::Pattern,
    condition: &Condition,
    context: &PatternContext<'_>,
    budget: &mut MatchBudget,
) -> Result<Vec<Bindings>, Error> {
    match pattern.cardinality {
        Cardinality::One => {
            let candidate_handles = filter_alpha(pattern, condition, context, budget)?;
            expand_bindings(
                pattern,
                context.bindings,
                &candidate_handles,
                context.max_bindings,
            )
        }
        Cardinality::Exists => {
            match_alpha_quantified(pattern, condition, context, Quantifier::Exists, budget)
        }
        Cardinality::Not => {
            match_alpha_quantified(pattern, condition, context, Quantifier::Not, budget)
        }
    }
}

fn filter_alpha(
    pattern: &compiled::Pattern,
    condition: &Condition,
    context: &PatternContext<'_>,
    budget: &mut MatchBudget,
) -> Result<Vec<FactHandle>, Error> {
    let mut filtered = Vec::new();
    for handle in context.candidate_handles {
        if matches_alpha_condition(pattern, condition, *handle, context.memory, budget)? {
            push_bounded(
                &mut filtered,
                *handle,
                context.max_bindings,
                "partial bindings",
            )?;
        }
    }
    Ok(filtered)
}

fn match_alpha_quantified(
    pattern: &compiled::Pattern,
    condition: &Condition,
    context: &PatternContext<'_>,
    quantifier: Quantifier,
    budget: &mut MatchBudget,
) -> Result<Vec<Bindings>, Error> {
    let mut found = false;
    for handle in context.candidate_handles {
        if matches_alpha_condition(pattern, condition, *handle, context.memory, budget)? {
            found = true;
            break;
        }
    }

    match quantifier {
        Quantifier::Exists if found => clone_bindings(context.bindings, context.max_bindings),
        Quantifier::Not if !found => clone_bindings(context.bindings, context.max_bindings),
        Quantifier::Exists | Quantifier::Not => Ok(Vec::new()),
    }
}

fn matches_alpha_condition(
    pattern: &compiled::Pattern,
    condition: &Condition,
    handle: FactHandle,
    memory: &Memory,
    budget: &mut MatchBudget,
) -> Result<bool, Error> {
    budget.visit_candidate()?;
    for predicate in &condition.predicates {
        let Predicate::Alpha(expr) = predicate else {
            unreachable!("alpha-only condition contains a Join predicate");
        };
        if !matches_alpha(pattern, expr, handle, memory)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn expand_bindings(
    pattern: &compiled::Pattern,
    bindings: &[Bindings],
    candidate_handles: &[FactHandle],
    max_bindings: usize,
) -> Result<Vec<Bindings>, Error> {
    let count = expanded_count(bindings.len(), candidate_handles.len(), max_bindings)?;

    let mut matched = Vec::new();
    reserve_bounded(&mut matched, count, max_bindings, "partial bindings")?;
    for binding_set in bindings {
        for handle in candidate_handles {
            matched.push(bind_candidate(pattern, binding_set, *handle));
        }
    }
    Ok(matched)
}

fn match_one(
    pattern: &compiled::Pattern,
    context: &PatternContext<'_>,
    lookup: Option<&JoinLookup<'_>>,
    alpha_cache: &mut AlphaCache,
    budget: &mut MatchBudget,
) -> Result<Vec<Bindings>, Error> {
    let mut matched = Vec::new();
    for binding_set in context.bindings {
        let candidate_handles = lookup
            .and_then(|lookup| lookup.candidates(binding_set, context.memory))
            .unwrap_or(context.candidate_handles);

        for handle in candidate_handles {
            let candidate = bind_candidate(pattern, binding_set, *handle);
            if matches_condition(
                pattern,
                context.condition,
                &candidate,
                *handle,
                context.memory,
                alpha_cache,
                budget,
            )? {
                push_bounded(
                    &mut matched,
                    candidate,
                    context.max_bindings,
                    "partial bindings",
                )?;
            }
        }
    }
    Ok(matched)
}

fn match_quantified(
    pattern: &compiled::Pattern,
    context: &PatternContext<'_>,
    quantifier: Quantifier,
    alpha_cache: &mut AlphaCache,
    budget: &mut MatchBudget,
) -> Result<Vec<Bindings>, Error> {
    let mut matched = Vec::new();
    for binding_set in context.bindings {
        let mut found = false;
        for handle in context.candidate_handles {
            let candidate = bind_candidate(pattern, binding_set, *handle);
            if matches_condition(
                pattern,
                context.condition,
                &candidate,
                *handle,
                context.memory,
                alpha_cache,
                budget,
            )? {
                found = true;
                break;
            }
        }
        match quantifier {
            Quantifier::Exists if found => {
                push_bounded(
                    &mut matched,
                    binding_set.clone(),
                    context.max_bindings,
                    "partial bindings",
                )?;
            }
            Quantifier::Not if !found => {
                push_bounded(
                    &mut matched,
                    binding_set.clone(),
                    context.max_bindings,
                    "partial bindings",
                )?;
            }
            Quantifier::Exists | Quantifier::Not => {}
        }
    }
    Ok(matched)
}

fn clone_bindings(bindings: &[Bindings], maximum: usize) -> Result<Vec<Bindings>, Error> {
    let mut cloned = Vec::new();
    reserve_bounded(&mut cloned, bindings.len(), maximum, "partial bindings")?;
    cloned.extend_from_slice(bindings);
    Ok(cloned)
}

fn bind_candidate(
    pattern: &compiled::Pattern,
    bindings: &Bindings,
    handle: FactHandle,
) -> Bindings {
    let mut candidate = bindings.clone();
    candidate.insert(pattern.binding.clone(), handle);
    candidate
}

fn matches_condition(
    pattern: &compiled::Pattern,
    condition: Option<&Condition>,
    binding_set: &Bindings,
    handle: FactHandle,
    memory: &Memory,
    alpha_cache: &mut AlphaCache,
    budget: &mut MatchBudget,
) -> Result<bool, Error> {
    budget.visit_candidate()?;
    let Some(condition) = condition else {
        return Ok(true);
    };
    let mut scope = None;

    for (predicate_index, predicate) in condition.predicates.iter().enumerate() {
        let matched = match predicate {
            Predicate::Alpha(expr) => {
                let key = (predicate_index, handle);
                let result = if let Some(result) = alpha_cache.get(&key) {
                    result.clone()
                } else {
                    let result = matches_alpha(pattern, expr, handle, memory);
                    alpha_cache.insert(key, result.clone());
                    result
                };
                result?
            }
            Predicate::Join(expr) => {
                let scope = scope.get_or_insert_with(|| build_scope(binding_set, memory));
                condition::evaluate(expr, scope)?
            }
        };

        if !matched {
            return Ok(false);
        }
    }

    Ok(true)
}

fn matches_alpha(
    pattern: &compiled::Pattern,
    expr: &Expr,
    handle: FactHandle,
    memory: &Memory,
) -> Result<bool, Error> {
    let mut scope = Scope::new();
    if let Some(fact) = memory.fact(handle) {
        scope.insert_fact(pattern.binding.clone(), fact);
    }
    condition::evaluate(expr, &scope)
}

fn build_scope<'a>(binding_set: &Bindings, memory: &'a Memory) -> Scope<'a> {
    binding_set
        .iter()
        .filter_map(|(binding, handle)| memory.fact(*handle).map(|fact| (binding.clone(), fact)))
        .fold(Scope::new(), |mut scope, (binding, fact)| {
            scope.insert_fact(binding, fact);
            scope
        })
}
