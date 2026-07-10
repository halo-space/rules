use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::expression::{Scope, evaluate};
use crate::model::{Cardinality, Fact, compiled};

use super::hit::{Bindings, Hit};
use super::memory::Memory;

pub(crate) fn match_rules(rules: &[compiled::Rule], memory: &Memory) -> Result<Vec<Hit>, Error> {
    let mut hits = Vec::new();

    for (rule_index, rule) in rules.iter().enumerate() {
        let bindings = match_patterns(&rule.when, memory)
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

fn match_patterns(patterns: &[compiled::Pattern], memory: &Memory) -> Result<Vec<Bindings>, Error> {
    let mut bindings = vec![Bindings::new()];

    for pattern in patterns {
        let candidate_indices = memory.candidate_indices(&pattern.fact_type);
        let next_bindings = match pattern.cardinality {
            Cardinality::One => match_one(pattern, &bindings, candidate_indices, memory.facts())?,
            Cardinality::Exists => {
                match_quantified(pattern, &bindings, candidate_indices, memory.facts(), true)?
            }
            Cardinality::Not => {
                match_quantified(pattern, &bindings, candidate_indices, memory.facts(), false)?
            }
        };

        bindings = next_bindings;

        if bindings.is_empty() {
            break;
        }
    }

    Ok(bindings)
}

fn match_one(
    pattern: &compiled::Pattern,
    bindings: &[Bindings],
    candidate_indices: &[usize],
    facts: &[Fact],
) -> Result<Vec<Bindings>, Error> {
    let mut matched = Vec::new();
    for binding_set in bindings {
        for candidate_index in candidate_indices {
            let candidate = bind_candidate(pattern, binding_set, *candidate_index);
            if matches_where(pattern, &candidate, facts)? {
                matched.push(candidate);
            }
        }
    }
    Ok(matched)
}

fn match_quantified(
    pattern: &compiled::Pattern,
    bindings: &[Bindings],
    candidate_indices: &[usize],
    facts: &[Fact],
    expected: bool,
) -> Result<Vec<Bindings>, Error> {
    let mut matched = Vec::new();
    for binding_set in bindings {
        let mut found = false;
        for candidate_index in candidate_indices {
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
    pattern: &compiled::Pattern,
    bindings: &Bindings,
    candidate_index: usize,
) -> Bindings {
    let mut candidate = bindings.clone();
    candidate.insert(pattern.binding.clone(), candidate_index);
    candidate
}

fn matches_where(
    pattern: &compiled::Pattern,
    binding_set: &Bindings,
    facts: &[Fact],
) -> Result<bool, Error> {
    let Some(where_expr) = &pattern.where_expr else {
        return Ok(true);
    };

    let scope = build_scope(binding_set, facts);
    let value = evaluate(where_expr, &scope)?;

    value.as_bool().ok_or_else(|| {
        Error::new(
            ErrorCode::ExpressionEvaluation,
            "pattern where expression must evaluate to boolean",
        )
    })
}

fn build_scope(binding_set: &Bindings, facts: &[Fact]) -> Scope {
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
