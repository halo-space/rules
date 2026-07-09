use std::collections::HashMap;

use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::expression::{Scope, evaluate};
use crate::model::{Compiled, CompiledPattern, Fact};

use super::hit::Hit;

type BindingSet = HashMap<String, usize>;

pub(crate) fn match_rules(compiled: &Compiled, facts: &[Fact]) -> Result<Vec<Hit>, Error> {
    let facts_by_type = group_facts_by_type(facts);
    let mut hits = Vec::new();

    for (rule_index, rule) in compiled.rules.iter().enumerate() {
        let bindings = match_patterns(&rule.when, &facts_by_type, facts)?;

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
        let Some(candidates) = facts_by_type.get(pattern.fact_type.as_str()) else {
            return Ok(Vec::new());
        };

        let mut next_bindings = Vec::new();

        for binding_set in &bindings {
            for candidate_index in candidates {
                if binding_set.contains_key(&pattern.binding) {
                    return Err(Error::new(
                        ErrorCode::PatternDuplicatedBinding,
                        format!("duplicated binding `{}`", pattern.binding),
                    ));
                }

                let mut next = binding_set.clone();
                next.insert(pattern.binding.clone(), *candidate_index);

                if matches_where(pattern, &next, facts)? {
                    next_bindings.push(next);
                }
            }
        }

        bindings = next_bindings;

        if bindings.is_empty() {
            break;
        }
    }

    Ok(bindings)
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
