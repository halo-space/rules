use std::collections::HashMap;

use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::expression::{Expr, Scope, evaluate};
use crate::model::{
    Cardinality, Fact, compiled,
    compiled::{Condition, Lookup, Predicate},
};

use super::hit::{Bindings, Hit};
use super::memory::Memory;

type AlphaCache = HashMap<(usize, usize), Result<bool, Error>>;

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
        let next_bindings = match &pattern.condition {
            Some(condition) if alpha_only(condition) => match_alpha(
                pattern,
                condition,
                &bindings,
                candidate_indices,
                memory.facts(),
            )?,
            condition => {
                let condition = condition.as_ref();
                let mut alpha_cache = AlphaCache::new();
                let lookup = if pattern.cardinality == Cardinality::One {
                    condition
                        .and_then(|condition| condition.lookup.as_ref())
                        .and_then(|lookup| {
                            JoinLookup::build(lookup, candidate_indices, memory.facts())
                        })
                } else {
                    None
                };

                match pattern.cardinality {
                    Cardinality::One => match_one(
                        pattern,
                        condition,
                        &bindings,
                        candidate_indices,
                        memory.facts(),
                        lookup.as_ref(),
                        &mut alpha_cache,
                    )?,
                    Cardinality::Exists => match_quantified(
                        pattern,
                        condition,
                        &bindings,
                        candidate_indices,
                        memory.facts(),
                        true,
                        &mut alpha_cache,
                    )?,
                    Cardinality::Not => match_quantified(
                        pattern,
                        condition,
                        &bindings,
                        candidate_indices,
                        memory.facts(),
                        false,
                        &mut alpha_cache,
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
    bindings: &[Bindings],
    candidate_indices: &[usize],
    facts: &[Fact],
) -> Result<Vec<Bindings>, Error> {
    match pattern.cardinality {
        Cardinality::One => {
            let candidate_indices = filter_alpha(pattern, condition, candidate_indices, facts)?;
            Ok(expand_bindings(pattern, bindings, &candidate_indices))
        }
        Cardinality::Exists => {
            match_alpha_quantified(pattern, condition, bindings, candidate_indices, facts, true)
        }
        Cardinality::Not => match_alpha_quantified(
            pattern,
            condition,
            bindings,
            candidate_indices,
            facts,
            false,
        ),
    }
}

fn filter_alpha(
    pattern: &compiled::Pattern,
    condition: &Condition,
    candidate_indices: &[usize],
    facts: &[Fact],
) -> Result<Vec<usize>, Error> {
    let mut filtered = Vec::with_capacity(candidate_indices.len());
    for candidate_index in candidate_indices {
        if matches_alpha_condition(pattern, condition, *candidate_index, facts)? {
            filtered.push(*candidate_index);
        }
    }
    Ok(filtered)
}

fn match_alpha_quantified(
    pattern: &compiled::Pattern,
    condition: &Condition,
    bindings: &[Bindings],
    candidate_indices: &[usize],
    facts: &[Fact],
    expected: bool,
) -> Result<Vec<Bindings>, Error> {
    let mut found = false;
    for candidate_index in candidate_indices {
        if matches_alpha_condition(pattern, condition, *candidate_index, facts)? {
            found = true;
            break;
        }
    }

    if found == expected {
        Ok(bindings.to_vec())
    } else {
        Ok(Vec::new())
    }
}

fn matches_alpha_condition(
    pattern: &compiled::Pattern,
    condition: &Condition,
    candidate_index: usize,
    facts: &[Fact],
) -> Result<bool, Error> {
    for predicate in &condition.predicates {
        let Predicate::Alpha(expr) = predicate else {
            unreachable!("alpha-only condition contains a Join predicate");
        };
        if !matches_alpha(pattern, expr, candidate_index, facts)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn expand_bindings(
    pattern: &compiled::Pattern,
    bindings: &[Bindings],
    candidate_indices: &[usize],
) -> Vec<Bindings> {
    let mut matched = Vec::new();
    for binding_set in bindings {
        for candidate_index in candidate_indices {
            matched.push(bind_candidate(pattern, binding_set, *candidate_index));
        }
    }
    matched
}

fn match_one(
    pattern: &compiled::Pattern,
    condition: Option<&Condition>,
    bindings: &[Bindings],
    candidate_indices: &[usize],
    facts: &[Fact],
    lookup: Option<&JoinLookup<'_>>,
    alpha_cache: &mut AlphaCache,
) -> Result<Vec<Bindings>, Error> {
    let mut matched = Vec::new();
    for binding_set in bindings {
        let candidate_indices = lookup
            .and_then(|lookup| lookup.candidates(binding_set, facts))
            .unwrap_or(candidate_indices);

        for candidate_index in candidate_indices {
            let candidate = bind_candidate(pattern, binding_set, *candidate_index);
            if matches_condition(
                pattern,
                condition,
                &candidate,
                *candidate_index,
                facts,
                alpha_cache,
            )? {
                matched.push(candidate);
            }
        }
    }
    Ok(matched)
}

fn match_quantified(
    pattern: &compiled::Pattern,
    condition: Option<&Condition>,
    bindings: &[Bindings],
    candidate_indices: &[usize],
    facts: &[Fact],
    expected: bool,
    alpha_cache: &mut AlphaCache,
) -> Result<Vec<Bindings>, Error> {
    let mut matched = Vec::new();
    for binding_set in bindings {
        let mut found = false;
        for candidate_index in candidate_indices {
            let candidate = bind_candidate(pattern, binding_set, *candidate_index);
            if matches_condition(
                pattern,
                condition,
                &candidate,
                *candidate_index,
                facts,
                alpha_cache,
            )? {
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

fn matches_condition(
    pattern: &compiled::Pattern,
    condition: Option<&Condition>,
    binding_set: &Bindings,
    candidate_index: usize,
    facts: &[Fact],
    alpha_cache: &mut AlphaCache,
) -> Result<bool, Error> {
    let Some(condition) = condition else {
        return Ok(true);
    };
    let mut scope = None;

    for (predicate_index, predicate) in condition.predicates.iter().enumerate() {
        let matched = match predicate {
            Predicate::Alpha(expr) => {
                let key = (predicate_index, candidate_index);
                let result = if let Some(result) = alpha_cache.get(&key) {
                    result.clone()
                } else {
                    let result = matches_alpha(pattern, expr, candidate_index, facts);
                    alpha_cache.insert(key, result.clone());
                    result
                };
                result?
            }
            Predicate::Join(expr) => {
                let scope = scope.get_or_insert_with(|| build_scope(binding_set, facts));
                evaluate_condition(expr, scope)?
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
    candidate_index: usize,
    facts: &[Fact],
) -> Result<bool, Error> {
    let mut scope = Scope::new();
    if let Some(fact) = facts.get(candidate_index) {
        scope.insert(pattern.binding.clone(), fact_to_value(fact));
    }
    evaluate_condition(expr, &scope)
}

fn evaluate_condition(expr: &Expr, scope: &Scope) -> Result<bool, Error> {
    let value = evaluate(expr, scope)?;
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

struct JoinLookup<'a> {
    descriptor: &'a Lookup,
    kind: Option<KeyKind>,
    buckets: HashMap<Key, Vec<usize>>,
}

impl<'a> JoinLookup<'a> {
    fn build(descriptor: &'a Lookup, candidate_indices: &[usize], facts: &[Fact]) -> Option<Self> {
        let mut kind = None;
        let mut buckets: HashMap<Key, Vec<usize>> = HashMap::new();

        for candidate_index in candidate_indices {
            let fact = facts.get(*candidate_index)?;
            let key = fact_key(fact, &descriptor.current)?;
            let key_kind = key.kind();
            if kind.is_some_and(|kind| kind != key_kind) {
                return None;
            }
            kind = Some(key_kind);
            buckets.entry(key).or_default().push(*candidate_index);
        }

        Some(Self {
            descriptor,
            kind,
            buckets,
        })
    }

    fn candidates<'b>(&'b self, bindings: &Bindings, facts: &[Fact]) -> Option<&'b [usize]> {
        let Some(kind) = self.kind else {
            return Some(&[]);
        };
        let fact_index = bindings.get(&self.descriptor.binding)?;
        let fact = facts.get(*fact_index)?;
        let key = fact_key(fact, &self.descriptor.previous)?;
        if key.kind() != kind {
            return None;
        }

        Some(
            self.buckets
                .get(&key)
                .map(Vec::as_slice)
                .unwrap_or_default(),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyKind {
    String,
    Bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Key {
    String(String),
    Bool(bool),
}

impl Key {
    const fn kind(&self) -> KeyKind {
        match self {
            Self::String(_) => KeyKind::String,
            Self::Bool(_) => KeyKind::Bool,
        }
    }
}

fn fact_key(fact: &Fact, fields: &[String]) -> Option<Key> {
    let (field, remaining) = fields.split_first()?;
    match field.as_str() {
        "id" if remaining.is_empty() => Some(Key::String(fact.id.clone())),
        "type" if remaining.is_empty() => Some(Key::String(fact.fact_type.clone())),
        "id" | "type" => None,
        "data" => value_key(&fact.data, remaining),
        field => {
            let Value::Object(data) = &fact.data else {
                return None;
            };
            value_key(data.get(field)?, remaining)
        }
    }
}

fn value_key(value: &Value, fields: &[String]) -> Option<Key> {
    let mut current = value;
    for field in fields {
        let Value::Object(object) = current else {
            return None;
        };
        current = object.get(field)?;
    }

    match current {
        Value::String(value) => Some(Key::String(value.clone())),
        Value::Bool(value) => Some(Key::Bool(*value)),
        _ => None,
    }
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Bindings, JoinLookup};
    use crate::model::{Fact, compiled::Lookup};

    #[test]
    fn join_lookup_preserves_bucket_candidate_order() {
        let facts = vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("order", "order-2", json!({ "userId": "user-1" })),
            Fact::new("order", "order-x", json!({ "userId": "user-2" })),
            Fact::new("order", "order-1", json!({ "userId": "user-1" })),
        ];
        let descriptor = Lookup {
            current: vec!["userId".to_owned()],
            binding: "user".to_owned(),
            previous: vec!["id".to_owned()],
        };
        let lookup = JoinLookup::build(&descriptor, &[1, 2, 3], &facts)
            .expect("homogeneous string keys should build a lookup");
        let bindings = Bindings::from([("user".to_owned(), 0)]);

        assert_eq!(
            lookup.candidates(&bindings, &facts),
            Some([1, 3].as_slice())
        );
    }

    #[test]
    fn join_lookup_rejects_heterogeneous_candidate_keys() {
        let facts = vec![
            Fact::new("order", "order-1", json!({ "userId": "user-1" })),
            Fact::new("order", "order-2", json!({ "userId": 2 })),
        ];
        let descriptor = Lookup {
            current: vec!["userId".to_owned()],
            binding: "user".to_owned(),
            previous: vec!["id".to_owned()],
        };

        assert!(JoinLookup::build(&descriptor, &[0, 1], &facts).is_none());
    }
}
