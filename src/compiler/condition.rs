use std::collections::HashSet;

use super::Compiler;
use crate::error::{Error, ErrorCode, Phase};
use crate::expression;
use crate::model::{Mode, compiled, typed};

use super::validation;

pub(super) fn compile(
    rule: &typed::Rule,
    compiler: &Compiler,
    payload_names: &HashSet<String>,
    var_names: &HashSet<String>,
) -> Result<(Vec<compiled::Pattern>, HashSet<String>), Error> {
    let mut seen_bindings = HashSet::new();
    let mut exposed_bindings = HashSet::new();
    let mut patterns = Vec::with_capacity(rule.when.len());

    for (index, pattern) in rule.when.iter().enumerate() {
        if payload_names.contains(&pattern.binding) {
            return Err(Error::new(
                ErrorCode::DuplicatePatternBinding,
                format!(
                    "Pattern binding `{}` conflicts with a payload",
                    pattern.binding
                ),
            )
            .with_rule_id(rule.id.clone())
            .at(
                Phase::Compile,
                format!("rules[{}].when[{index}].as", rule.sequence),
            ));
        }
        if !seen_bindings.insert(pattern.binding.clone()) {
            return Err(Error::new(
                ErrorCode::DuplicatePatternBinding,
                format!(
                    "duplicate pattern binding `{}` in rule `{}`",
                    pattern.binding, rule.id,
                ),
            )
            .with_rule_id(rule.id.clone())
            .at(
                Phase::Compile,
                format!("rules[{}].when[{index}].as", rule.sequence),
            ));
        }

        let condition = parse(
            pattern.where_expr.as_deref(),
            &pattern.binding,
            &exposed_bindings,
            &rule.id,
            compiler,
            payload_names,
            var_names,
        )
        .map_err(|error| {
            error.at(
                Phase::Compile,
                format!("rules[{}].when[{index}].where", rule.sequence),
            )
        })?;

        if pattern.mode == Mode::One {
            exposed_bindings.insert(pattern.binding.clone());
        }

        patterns.push(compiled::Pattern {
            fact_type: pattern.fact_type.clone(),
            binding: pattern.binding.clone(),
            mode: pattern.mode,
            condition,
        });
    }

    Ok((patterns, exposed_bindings))
}

#[cfg(test)]
pub(super) fn parse_condition(
    source: Option<&str>,
    binding: &str,
    exposed_bindings: &HashSet<String>,
    rule_id: &str,
    limits: &crate::Limits,
) -> Result<Option<compiled::Condition>, Error> {
    parse(
        source,
        binding,
        exposed_bindings,
        rule_id,
        &Compiler::with_limits(*limits),
        &HashSet::new(),
        &HashSet::new(),
    )
}

fn parse(
    source: Option<&str>,
    binding: &str,
    exposed_bindings: &HashSet<String>,
    rule_id: &str,
    compiler: &Compiler,
    payload_names: &HashSet<String>,
    var_names: &HashSet<String>,
) -> Result<Option<compiled::Condition>, Error> {
    let Some(source) = source else {
        return Ok(None);
    };

    let expr = compiler
        .parse(source)
        .map_err(|error| error.with_rule_id(rule_id.to_owned()))?;
    let references = expression::references(&expr);
    let mut allowed = exposed_bindings.clone();
    allowed.insert(binding.to_owned());
    allowed.extend(payload_names.iter().cloned());
    allowed.extend(var_names.iter().cloned());
    validation::reference_names(
        &references,
        &allowed,
        ErrorCode::UnknownPatternReference,
        rule_id,
    )?;

    let predicates = expression::split_conjunction(expr)
        .into_iter()
        .map(|expr| {
            if expression::references(&expr).iter().all(|reference| {
                !exposed_bindings.contains(reference) && !var_names.contains(reference)
            }) {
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
    let current_fields = plain_fields(&current.fields, &current.optional)?;
    let previous_fields = plain_fields(&previous.fields, &previous.optional)?;
    if current_fields.is_empty() || previous_fields.is_empty() {
        return None;
    }

    Some(compiled::Lookup {
        current: current_fields,
        binding: previous.root.clone(),
        previous: previous_fields,
    })
}

fn plain_fields(fields: &[crate::expression::Segment], optional: &[bool]) -> Option<Vec<String>> {
    if optional.len() != fields.len() || optional.iter().any(|safe| *safe) {
        return None;
    }
    fields
        .iter()
        .map(|field| match field {
            crate::expression::Segment::Field(field) => Some(field.clone()),
            crate::expression::Segment::Index(_) | crate::expression::Segment::Key(_) => None,
        })
        .collect()
}
