use std::collections::HashMap;

use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::expression::{Scope, evaluate};
use crate::model::{Cardinality, CompiledPattern, CompiledRule, Fact};

use super::hit::Hit;

type BindingSet = HashMap<String, usize>;

pub(crate) fn match_rules(rules: &[CompiledRule], facts: &[Fact]) -> Result<Vec<Hit>, Error> {
    let facts_by_type = group_facts_by_type(facts);
    let mut hits = Vec::new();

    for (rule_index, rule) in rules.iter().enumerate() {
        let bindings = match_patterns(&rule.when, &facts_by_type, facts)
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

fn group_facts_by_type(facts: &[Fact]) -> HashMap<&str, Vec<usize>> {
    let mut grouped: HashMap<&str, Vec<usize>> = HashMap::new();

    for (index, fact) in facts.iter().enumerate() {
        grouped.entry(&fact.fact_type).or_default().push(index);
    }

    grouped
}

fn match_patterns(
    patterns: &[CompiledPattern],
    facts_by_type: &HashMap<&str, Vec<usize>>,
    facts: &[Fact],
) -> Result<Vec<BindingSet>, Error> {
    let mut bindings = vec![BindingSet::new()];

    for pattern in patterns {
        let candidates = facts_by_type
            .get(pattern.fact_type.as_str())
            .map(Vec::as_slice)
            .unwrap_or_default();
        let next_bindings = match pattern.cardinality {
            Cardinality::One => match_one(pattern, &bindings, candidates, facts)?,
            Cardinality::Exists => match_quantified(pattern, &bindings, candidates, facts, true)?,
            Cardinality::Not => match_quantified(pattern, &bindings, candidates, facts, false)?,
        };

        bindings = next_bindings;

        if bindings.is_empty() {
            break;
        }
    }

    Ok(bindings)
}

fn match_one(
    pattern: &CompiledPattern,
    bindings: &[BindingSet],
    candidates: &[usize],
    facts: &[Fact],
) -> Result<Vec<BindingSet>, Error> {
    let mut matched = Vec::new();
    for binding_set in bindings {
        for candidate_index in candidates {
            let candidate = bind_candidate(pattern, binding_set, *candidate_index);
            if matches_where(pattern, &candidate, facts)? {
                matched.push(candidate);
            }
        }
    }
    Ok(matched)
}

fn match_quantified(
    pattern: &CompiledPattern,
    bindings: &[BindingSet],
    candidates: &[usize],
    facts: &[Fact],
    expected: bool,
) -> Result<Vec<BindingSet>, Error> {
    let mut matched = Vec::new();
    for binding_set in bindings {
        let mut found = false;
        for candidate_index in candidates {
            let candidate = bind_candidate(pattern, binding_set, *candidate_index);
            if matches_where(pattern, &candidate, facts)? {
                found = true;
                break;
            }
        }
        if found == expected {
            matched.push(binding_set.clone());
        }
    }
    Ok(matched)
}

fn bind_candidate(
    pattern: &CompiledPattern,
    bindings: &BindingSet,
    candidate_index: usize,
) -> BindingSet {
    let mut candidate = bindings.clone();
    candidate.insert(pattern.binding.clone(), candidate_index);
    candidate
}

fn matches_where(
    pattern: &CompiledPattern,
    binding_set: &BindingSet,
    facts: &[Fact],
) -> Result<bool, Error> {
    let Some(where_expr) = &pattern.where_expr else {
        return Ok(true);
    };

    let scope = build_scope(binding_set, facts);
    let value = evaluate(where_expr, &scope)?;

    value.as_bool().ok_or_else(|| {
        Error::new(
            ErrorCode::ExpressionEvalError,
            "pattern where expression must evaluate to boolean",
        )
    })
}

fn build_scope(binding_set: &BindingSet, facts: &[Fact]) -> Scope {
    binding_set
        .iter()
        .filter_map(|(binding, fact_index)| {
            facts
                .get(*fact_index)
                .map(|fact| (binding.clone(), fact_to_value(fact)))
        })
        .collect()
}

pub(crate) fn fact_to_value(fact: &Fact) -> Value {
    match &fact.data {
        Value::Object(data) => {
            let mut object = data.clone();
            object.insert("id".to_owned(), Value::String(fact.id.clone()));
            object.insert("type".to_owned(), Value::String(fact.fact_type.clone()));
            object.insert("data".to_owned(), fact.data.clone());
            Value::Object(object)
        }
        data => {
            let mut object = serde_json::Map::new();
            object.insert("id".to_owned(), Value::String(fact.id.clone()));
            object.insert("type".to_owned(), Value::String(fact.fact_type.clone()));
            object.insert("data".to_owned(), data.clone());
            Value::Object(object)
        }
    }
}
