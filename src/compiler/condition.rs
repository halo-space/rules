use std::collections::HashSet;

use crate::error::{Error, ErrorCode};
use crate::expression;
use crate::limits::Limits;
use crate::model::{Cardinality, compiled, typed};

use super::validation;

pub(super) fn compile_patterns(
    rule: &typed::Rule,
    limits: &Limits,
) -> Result<(Vec<compiled::Pattern>, HashSet<String>), Error> {
    let mut seen_bindings = HashSet::new();
    let mut exposed_bindings = HashSet::new();
    let mut patterns = Vec::with_capacity(rule.when.len());

    for pattern in &rule.when {
        if !seen_bindings.insert(pattern.binding.clone()) {
            return Err(Error::new(
                ErrorCode::DuplicatePatternBinding,
                format!(
                    "duplicate pattern binding `{}` in rule `{}`",
                    pattern.binding, rule.id,
                ),
            )
            .with_rule_id(rule.id.clone()));
        }

        let condition = compile_pattern_condition(
            pattern.where_expr.as_deref(),
            &pattern.binding,
            &exposed_bindings,
            &rule.id,
            limits,
        )?;

        if pattern.cardinality == Cardinality::One {
            exposed_bindings.insert(pattern.binding.clone());
        }

        patterns.push(compiled::Pattern {
            fact_type: pattern.fact_type.clone(),
            binding: pattern.binding.clone(),
            cardinality: pattern.cardinality,
            condition,
        });
    }

    Ok((patterns, exposed_bindings))
}

pub(super) fn compile_pattern_condition(
    source: Option<&str>,
    binding: &str,
    exposed_bindings: &HashSet<String>,
    rule_id: &str,
    limits: &Limits,
) -> Result<Option<compiled::Condition>, Error> {
    let Some(source) = source else {
        return Ok(None);
    };

    let expr = expression::parse(source, limits)
        .map_err(|error| error.with_rule_id(rule_id.to_owned()))?;
    let references = expression::references(&expr);
    let mut allowed = exposed_bindings.clone();
    allowed.insert(binding.to_owned());
    validation::reference_names(
        &references,
        &allowed,
        ErrorCode::UnknownPatternReference,
        rule_id,
    )?;

    let predicates = expression::split_conjunction(expr)
        .into_iter()
        .map(|expr| {
            if expression::references(&expr)
                .iter()
                .all(|reference| !exposed_bindings.contains(reference))
            {
                compiled::Predicate::Alpha(expr)
            } else {
                compiled::Predicate::Join(expr)
            }
        })
        .collect::<Vec<_>>();
    let lookups = predicates
        .iter()
        .map_while(|predicate| compile_lookup(predicate, binding, exposed_bindings))
        .collect();

    Ok(Some(compiled::Condition {
        predicates,
        lookups,
    }))
}

fn compile_lookup(
    predicate: &compiled::Predicate,
    binding: &str,
    exposed_bindings: &HashSet<String>,
) -> Option<compiled::Lookup> {
    let compiled::Predicate::Join(expr) = predicate else {
        return None;
    };
    let (left, right) = expression::equality_paths(expr)?;

    let (current, previous) = if left.root == binding && exposed_bindings.contains(&right.root) {
        (left, right)
    } else if right.root == binding && exposed_bindings.contains(&left.root) {
        (right, left)
    } else {
        return None;
    };
    if current.fields.is_empty() || previous.fields.is_empty() {
        return None;
    }

    Some(compiled::Lookup {
        current: current.fields.clone(),
        binding: previous.root.clone(),
        previous: previous.fields.clone(),
    })
}
