use std::collections::HashMap;

use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::expression::{Expr, NumberKey, Scope, evaluate, number_key};
use crate::limits::{Limits, resource_limit_error};
use crate::model::{
    Cardinality, Fact, compiled,
    compiled::{Condition, Lookup, Predicate},
};

use super::hit::{Bindings, Hit};
use super::memory::Memory;

type AlphaCache = HashMap<(usize, usize), Result<bool, Error>>;

struct PatternContext<'a> {
    condition: Option<&'a Condition>,
    bindings: &'a [Bindings],
    candidate_indices: &'a [usize],
    facts: &'a [Fact],
    max_bindings: usize,
}

#[derive(Clone, Copy)]
enum Quantifier {
    Exists,
    Not,
}

struct MatchBudget {
    candidate_visits: usize,
    max_candidate_visits: usize,
}

impl MatchBudget {
    const fn new(max_candidate_visits: usize) -> Self {
        Self {
            candidate_visits: 0,
            max_candidate_visits,
        }
    }

    fn visit_candidate(&mut self) -> Result<(), Error> {
        let attempted = self.candidate_visits.checked_add(1).ok_or_else(|| {
            resource_limit_error(
                "matcher candidate visits",
                self.max_candidate_visits,
                usize::MAX,
            )
        })?;
        if attempted > self.max_candidate_visits {
            return Err(resource_limit_error(
                "matcher candidate visits",
                self.max_candidate_visits,
                attempted,
            ));
        }
        self.candidate_visits = attempted;
        Ok(())
    }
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
        let candidate_indices = memory.candidate_indices(&pattern.fact_type);
        let condition = pattern.condition.as_ref();
        let context = PatternContext {
            condition,
            bindings: &bindings,
            candidate_indices,
            facts: memory.facts(),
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
                    JoinLookup::build(descriptors, candidate_indices, memory.facts(), budget)?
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
            let candidate_indices = filter_alpha(pattern, condition, context, budget)?;
            expand_bindings(
                pattern,
                context.bindings,
                &candidate_indices,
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
) -> Result<Vec<usize>, Error> {
    let mut filtered = Vec::new();
    for candidate_index in context.candidate_indices {
        if matches_alpha_condition(pattern, condition, *candidate_index, context.facts, budget)? {
            push_bounded(
                &mut filtered,
                *candidate_index,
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
    for candidate_index in context.candidate_indices {
        if matches_alpha_condition(pattern, condition, *candidate_index, context.facts, budget)? {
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
    candidate_index: usize,
    facts: &[Fact],
    budget: &mut MatchBudget,
) -> Result<bool, Error> {
    budget.visit_candidate()?;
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
    max_bindings: usize,
) -> Result<Vec<Bindings>, Error> {
    let count = expanded_count(bindings.len(), candidate_indices.len(), max_bindings)?;

    let mut matched = Vec::new();
    reserve_bounded(&mut matched, count, max_bindings, "partial bindings")?;
    for binding_set in bindings {
        for candidate_index in candidate_indices {
            matched.push(bind_candidate(pattern, binding_set, *candidate_index));
        }
    }
    Ok(matched)
}

fn expanded_count(bindings: usize, candidates: usize, maximum: usize) -> Result<usize, Error> {
    let count = bindings
        .checked_mul(candidates)
        .ok_or_else(|| resource_limit_error("partial bindings", maximum, usize::MAX))?;
    if count > maximum {
        return Err(resource_limit_error("partial bindings", maximum, count));
    }
    Ok(count)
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
        let candidate_indices = lookup
            .and_then(|lookup| lookup.candidates(binding_set, context.facts))
            .unwrap_or(context.candidate_indices);

        for candidate_index in candidate_indices {
            let candidate = bind_candidate(pattern, binding_set, *candidate_index);
            if matches_condition(
                pattern,
                context.condition,
                &candidate,
                *candidate_index,
                context.facts,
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
        for candidate_index in context.candidate_indices {
            let candidate = bind_candidate(pattern, binding_set, *candidate_index);
            if matches_condition(
                pattern,
                context.condition,
                &candidate,
                *candidate_index,
                context.facts,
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

fn push_bounded<T>(
    values: &mut Vec<T>,
    value: T,
    maximum: usize,
    resource: &str,
) -> Result<(), Error> {
    reserve_bounded(values, 1, maximum, resource)?;
    values.push(value);
    Ok(())
}

fn reserve_bounded<T>(
    values: &mut Vec<T>,
    additional: usize,
    maximum: usize,
    resource: &str,
) -> Result<(), Error> {
    let attempted = values
        .len()
        .checked_add(additional)
        .ok_or_else(|| resource_limit_error(resource, maximum, usize::MAX))?;
    if attempted > maximum {
        return Err(resource_limit_error(resource, maximum, attempted));
    }

    values.try_reserve(additional).map_err(|_| {
        Error::new(
            ErrorCode::ResourceLimitExceeded,
            format!("unable to reserve capacity for {resource}"),
        )
    })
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
        scope.insert_fact(pattern.binding.clone(), fact);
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

fn build_scope<'a>(binding_set: &Bindings, facts: &'a [Fact]) -> Scope<'a> {
    binding_set
        .iter()
        .filter_map(|(binding, fact_index)| {
            facts.get(*fact_index).map(|fact| (binding.clone(), fact))
        })
        .fold(Scope::new(), |mut scope, (binding, fact)| {
            scope.insert_fact(binding, fact);
            scope
        })
}

struct JoinLookup<'a> {
    descriptors: &'a [Lookup],
    state: LookupState,
}

enum LookupState {
    Empty,
    Ready {
        shape: KeyShape,
        buckets: HashMap<JoinKey, Vec<usize>>,
    },
}

impl<'a> JoinLookup<'a> {
    fn build(
        descriptors: &'a [Lookup],
        candidate_indices: &[usize],
        facts: &[Fact],
        budget: &mut MatchBudget,
    ) -> Result<Option<Self>, Error> {
        if descriptors.is_empty() {
            return Ok(None);
        }

        let Some((first_candidate_index, remaining_candidate_indices)) =
            candidate_indices.split_first()
        else {
            return Ok(Some(Self {
                descriptors,
                state: LookupState::Empty,
            }));
        };

        budget.visit_candidate()?;
        let Some(first_fact) = facts.get(*first_candidate_index) else {
            return Ok(None);
        };
        let Some(first_key) = candidate_key(first_fact, descriptors) else {
            return Ok(None);
        };
        let shape = first_key.shape();
        let mut buckets: HashMap<JoinKey, Vec<usize>> = HashMap::new();
        buckets
            .entry(first_key)
            .or_default()
            .push(*first_candidate_index);

        for candidate_index in remaining_candidate_indices {
            budget.visit_candidate()?;
            let Some(fact) = facts.get(*candidate_index) else {
                return Ok(None);
            };
            let Some(key) = candidate_key(fact, descriptors) else {
                return Ok(None);
            };
            if !key.matches_shape(&shape) {
                return Ok(None);
            }
            buckets.entry(key).or_default().push(*candidate_index);
        }

        Ok(Some(Self {
            descriptors,
            state: LookupState::Ready { shape, buckets },
        }))
    }

    fn candidates<'b>(&'b self, bindings: &Bindings, facts: &[Fact]) -> Option<&'b [usize]> {
        match &self.state {
            LookupState::Empty => Some(&[]),
            LookupState::Ready { shape, buckets } => {
                let key = binding_key(bindings, facts, self.descriptors)?;
                if !key.matches_shape(shape) {
                    return None;
                }

                Some(buckets.get(&key).map(Vec::as_slice).unwrap_or_default())
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum JoinKey {
    Scalar(Key),
    Composite(Vec<Key>),
}

impl JoinKey {
    fn shape(&self) -> KeyShape {
        match self {
            Self::Scalar(key) => KeyShape::Scalar(key.kind()),
            Self::Composite(keys) => KeyShape::Composite(keys.iter().map(Key::kind).collect()),
        }
    }

    fn matches_shape(&self, shape: &KeyShape) -> bool {
        match (self, shape) {
            (Self::Scalar(key), KeyShape::Scalar(kind)) => key.kind() == *kind,
            (Self::Composite(keys), KeyShape::Composite(kinds)) => {
                keys.len() == kinds.len()
                    && keys
                        .iter()
                        .zip(kinds)
                        .all(|(key, kind)| key.kind() == *kind)
            }
            (Self::Scalar(_), KeyShape::Composite(_))
            | (Self::Composite(_), KeyShape::Scalar(_)) => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum KeyShape {
    Scalar(KeyKind),
    Composite(Vec<KeyKind>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyKind {
    String,
    Bool,
    Number,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Key {
    String(String),
    Bool(bool),
    Number(NumberKey),
}

impl Key {
    const fn kind(&self) -> KeyKind {
        match self {
            Self::String(_) => KeyKind::String,
            Self::Bool(_) => KeyKind::Bool,
            Self::Number(_) => KeyKind::Number,
        }
    }
}

fn candidate_key(fact: &Fact, descriptors: &[Lookup]) -> Option<JoinKey> {
    match descriptors {
        [] => None,
        [descriptor] => fact_key(fact, &descriptor.current).map(JoinKey::Scalar),
        descriptors => descriptors
            .iter()
            .map(|descriptor| fact_key(fact, &descriptor.current))
            .collect::<Option<Vec<_>>>()
            .map(JoinKey::Composite),
    }
}

fn binding_key(bindings: &Bindings, facts: &[Fact], descriptors: &[Lookup]) -> Option<JoinKey> {
    match descriptors {
        [] => None,
        [descriptor] => previous_key(bindings, facts, descriptor).map(JoinKey::Scalar),
        descriptors => descriptors
            .iter()
            .map(|descriptor| previous_key(bindings, facts, descriptor))
            .collect::<Option<Vec<_>>>()
            .map(JoinKey::Composite),
    }
}

fn previous_key(bindings: &Bindings, facts: &[Fact], descriptor: &Lookup) -> Option<Key> {
    let fact_index = bindings.get(&descriptor.binding)?;
    let fact = facts.get(*fact_index)?;
    fact_key(fact, &descriptor.previous)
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
        Value::Number(value) => number_key(value).map(Key::Number),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        AlphaCache, Bindings, JoinLookup, MatchBudget, PatternContext, Quantifier, expanded_count,
        match_quantified,
    };
    use crate::{
        ErrorCode,
        model::{
            Cardinality, Fact,
            compiled::{self, Lookup},
        },
    };

    #[test]
    fn binding_growth_rejects_usize_overflow() {
        let error =
            expanded_count(usize::MAX, 2, usize::MAX).expect_err("overflowing growth must fail");

        assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    }

    #[test]
    fn quantified_modes_preserve_only_the_expected_candidate_state() {
        let facts = [Fact::new("order", "order-1", json!({}))];
        let run = |quantifier, candidate_indices: &[usize]| {
            let pattern = compiled::Pattern {
                fact_type: "order".to_owned(),
                binding: "order".to_owned(),
                cardinality: Cardinality::Exists,
                condition: None,
            };
            let bindings = [Bindings::new()];
            let context = PatternContext {
                condition: None,
                bindings: &bindings,
                candidate_indices,
                facts: &facts,
                max_bindings: 1,
            };
            let mut alpha_cache = AlphaCache::new();
            let mut budget = MatchBudget::new(usize::MAX);

            match_quantified(
                &pattern,
                &context,
                quantifier,
                &mut alpha_cache,
                &mut budget,
            )
            .expect("quantified matching should succeed")
        };

        assert!(run(Quantifier::Exists, &[]).is_empty());
        assert_eq!(run(Quantifier::Not, &[]), vec![Bindings::new()]);
        assert_eq!(run(Quantifier::Exists, &[0]), vec![Bindings::new()]);
        assert!(run(Quantifier::Not, &[0]).is_empty());
    }

    #[test]
    fn empty_join_lookup_does_not_probe_bindings() {
        let descriptors = [Lookup {
            current: vec!["userId".to_owned()],
            binding: "missing".to_owned(),
            previous: vec!["id".to_owned()],
        }];
        let mut budget = MatchBudget::new(usize::MAX);
        let lookup = JoinLookup::build(&descriptors, &[], &[], &mut budget)
            .expect("empty lookup construction should stay within budget")
            .expect("valid descriptors should build an empty lookup");

        assert_eq!(lookup.candidates(&Bindings::new(), &[]), Some(&[][..]));
        assert_eq!(budget.candidate_visits, 0);
    }

    #[test]
    fn join_lookup_preserves_bucket_candidate_order() {
        let facts = vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("order", "order-2", json!({ "userId": "user-1" })),
            Fact::new("order", "order-x", json!({ "userId": "user-2" })),
            Fact::new("order", "order-1", json!({ "userId": "user-1" })),
        ];
        let descriptors = [Lookup {
            current: vec!["userId".to_owned()],
            binding: "user".to_owned(),
            previous: vec!["id".to_owned()],
        }];
        let mut budget = MatchBudget::new(usize::MAX);
        let lookup = JoinLookup::build(&descriptors, &[1, 2, 3], &facts, &mut budget)
            .expect("lookup construction should stay within budget")
            .expect("homogeneous string keys should build a lookup");
        let bindings = Bindings::from([("user".to_owned(), 0)]);

        assert_eq!(
            lookup.candidates(&bindings, &facts),
            Some([1, 3].as_slice())
        );
    }

    #[test]
    fn join_lookup_uses_numeric_equality_keys() {
        let facts = vec![
            Fact::new(
                "user",
                "user-1",
                json!({ "key": 9_223_372_036_854_775_808.0 }),
            ),
            Fact::new(
                "order",
                "order-2",
                json!({ "userKey": 9_223_372_036_854_775_808_u64 }),
            ),
            Fact::new(
                "order",
                "order-x",
                json!({ "userKey": 9_007_199_254_740_993_u64 }),
            ),
            Fact::new(
                "order",
                "order-1",
                json!({ "userKey": 9_223_372_036_854_775_808.0 }),
            ),
        ];
        let descriptors = [Lookup {
            current: vec!["userKey".to_owned()],
            binding: "user".to_owned(),
            previous: vec!["key".to_owned()],
        }];
        let mut budget = MatchBudget::new(usize::MAX);
        let lookup = JoinLookup::build(&descriptors, &[1, 2, 3], &facts, &mut budget)
            .expect("lookup construction should stay within budget")
            .expect("homogeneous numeric keys should build a lookup");
        let bindings = Bindings::from([("user".to_owned(), 0)]);

        assert_eq!(
            lookup.candidates(&bindings, &facts),
            Some([1, 3].as_slice())
        );
    }

    #[test]
    fn join_lookup_combines_components_from_different_bindings() {
        let facts = vec![
            Fact::new("account", "tenant-a", json!({})),
            Fact::new("user", "user-1", json!({ "key": 1.0 })),
            Fact::new(
                "order",
                "order-2",
                json!({ "tenantId": "tenant-a", "userKey": 1 }),
            ),
            Fact::new(
                "order",
                "order-x",
                json!({ "tenantId": "tenant-a", "userKey": 2 }),
            ),
            Fact::new(
                "order",
                "order-1",
                json!({ "tenantId": "tenant-a", "userKey": 1.0 }),
            ),
        ];
        let descriptors = [
            Lookup {
                current: vec!["tenantId".to_owned()],
                binding: "account".to_owned(),
                previous: vec!["id".to_owned()],
            },
            Lookup {
                current: vec!["userKey".to_owned()],
                binding: "user".to_owned(),
                previous: vec!["key".to_owned()],
            },
        ];
        let mut budget = MatchBudget::new(usize::MAX);
        let lookup = JoinLookup::build(&descriptors, &[2, 3, 4], &facts, &mut budget)
            .expect("lookup construction should stay within budget")
            .expect("homogeneous composite keys should build a lookup");
        let bindings = Bindings::from([("account".to_owned(), 0), ("user".to_owned(), 1)]);

        assert_eq!(
            lookup.candidates(&bindings, &facts),
            Some([2, 4].as_slice())
        );
    }

    #[test]
    fn join_lookup_rejects_heterogeneous_composite_component() {
        let facts = vec![
            Fact::new(
                "order",
                "order-1",
                json!({ "tenantId": "tenant-a", "userKey": 1 }),
            ),
            Fact::new(
                "order",
                "order-2",
                json!({ "tenantId": "tenant-a", "userKey": "1" }),
            ),
        ];
        let descriptors = [
            Lookup {
                current: vec!["tenantId".to_owned()],
                binding: "user".to_owned(),
                previous: vec!["tenant".to_owned()],
            },
            Lookup {
                current: vec!["userKey".to_owned()],
                binding: "user".to_owned(),
                previous: vec!["key".to_owned()],
            },
        ];
        let mut budget = MatchBudget::new(usize::MAX);

        assert!(
            JoinLookup::build(&descriptors, &[0, 1], &facts, &mut budget)
                .expect("lookup construction should stay within budget")
                .is_none()
        );
    }

    #[test]
    fn join_lookup_rejects_heterogeneous_candidate_keys() {
        let facts = vec![
            Fact::new("order", "order-1", json!({ "userId": "user-1" })),
            Fact::new("order", "order-2", json!({ "userId": 2 })),
        ];
        let descriptors = [Lookup {
            current: vec!["userId".to_owned()],
            binding: "user".to_owned(),
            previous: vec!["id".to_owned()],
        }];
        let mut budget = MatchBudget::new(usize::MAX);

        assert!(
            JoinLookup::build(&descriptors, &[0, 1], &facts, &mut budget)
                .expect("lookup construction should stay within budget")
                .is_none()
        );
    }
}
