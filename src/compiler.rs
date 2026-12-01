mod action;
mod condition;
mod input;
mod json;
mod normalize;
mod template;
mod validation;

#[cfg(test)]
mod tests;

use std::collections::{HashSet, VecDeque};

use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::limits::Limits;
use crate::model::{Compiled, Plan, Raw, Typed, compiled, typed};

pub(crate) fn from_json(input: &str, limits: &Limits) -> Result<Plan, Error> {
    from_value(parse_json(input)?, limits)
}

pub(crate) fn parse_json(input: &str) -> Result<Value, Error> {
    json::parse(input).map_err(|source| {
        if source.classify() == serde_json::error::Category::Data {
            Error::new(
                ErrorCode::InvalidSchema,
                format!("invalid JSON Rule IR schema: {source}"),
            )
        } else {
            Error::new(
                ErrorCode::InvalidJson,
                format!("invalid JSON Rule IR: {source}"),
            )
        }
    })
}

pub(crate) fn from_value(value: Value, limits: &Limits) -> Result<Plan, Error> {
    let raw = deserialize(value)?;
    input::validate(&raw, limits)?;
    let typed = normalize::normalize(raw)?;
    let compiled = compile(typed, limits)?;
    Ok(build_plan(compiled))
}

fn deserialize(value: Value) -> Result<Raw, Error> {
    serde_json::from_value(value).map_err(|source| {
        Error::new(
            ErrorCode::InvalidSchema,
            format!("invalid JSON Rule IR schema: {source}"),
        )
    })
}

fn compile(typed: Typed, limits: &Limits) -> Result<Compiled, Error> {
    let payload_names = typed
        .payloads
        .iter()
        .map(|payload| payload.name.clone())
        .collect::<std::collections::HashSet<_>>();
    let rules = typed
        .rules
        .into_iter()
        .map(|rule| {
            let enabled = rule.enabled;
            compile_entry(rule, limits, &payload_names).map(|compiled| (enabled, compiled))
        })
        .collect::<Result<Vec<_>, Error>>()?
        .into_iter()
        .filter_map(|(enabled, rule)| enabled.then_some(rule))
        .collect();

    Ok(Compiled {
        id: typed.id,
        version: typed.version,
        hit_policy: typed.hit_policy,
        payloads: typed
            .payloads
            .into_iter()
            .map(|payload| {
                let value = match (payload.value, payload.expression) {
                    (Some(value), None) => crate::expression::Expr::Literal(value),
                    (None, Some(expression)) => crate::expression::parse(&expression, limits)?,
                    _ => unreachable!("payload validation guarantees one source"),
                };
                validate_payload_type(payload.type_name.as_ref(), &value, &payload.name)?;
                Ok(compiled::Payload {
                    name: payload.name,
                    type_name: payload.type_name,
                    value,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?,
        rules,
    })
}

fn validate_payload_type(
    type_name: Option<&String>,
    value: &crate::expression::Expr,
    name: &str,
) -> Result<(), Error> {
    let Some(type_name) = type_name else {
        return Ok(());
    };
    let crate::expression::Expr::Literal(value) = value else {
        return Ok(());
    };
    let valid = match type_name.as_str() {
        "string" => value.is_string(),
        "number" => value.is_number(),
        "boolean" => value.is_boolean(),
        "object" => value.is_object(),
        "array" => value.is_array(),
        "null" => value.is_null(),
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(Error::new(
            ErrorCode::InvalidSchema,
            format!("payload `{name}` does not match declared type `{type_name}`"),
        ))
    }
}

fn compile_entry(
    rule: typed::Rule,
    limits: &Limits,
    payload_names: &std::collections::HashSet<String>,
) -> Result<compiled::Rule, Error> {
    let var_names = rule
        .vars
        .iter()
        .map(|var| var.name.clone())
        .collect::<std::collections::HashSet<_>>();
    if rule
        .when
        .iter()
        .any(|pattern| var_names.contains(&pattern.binding))
    {
        return Err(Error::new(
            ErrorCode::InvalidSchema,
            "var name conflicts with a Pattern binding",
        )
        .with_rule_id(rule.id.clone()));
    }
    let mut available_names = payload_names.clone();
    available_names.extend(rule.when.iter().map(|pattern| pattern.binding.clone()));
    let mut vars = Vec::with_capacity(rule.vars.len());
    for var in &rule.vars {
        let value = crate::expression::parse(&var.expression, limits)
            .map_err(|error| error.with_rule_id(rule.id.clone()))?;
        validation::references(
            &value,
            &available_names,
            ErrorCode::UnknownExpressionReference,
            &rule.id,
        )?;
        vars.push(compiled::Var {
            name: var.name.clone(),
            value,
        });
        available_names.insert(var.name.clone());
    }
    let (when, bindings) = condition::compile_patterns(&rule, limits, payload_names, &var_names)?;
    let actions = action::compile_actions(&rule, &bindings, payload_names, &var_names, limits)?;
    validate_var_visibility(&rule.id, &vars, &when, &actions, payload_names)?;

    Ok(compiled::Rule {
        when,
        actions,
        vars,
        id: rule.id,
        salience: rule.salience,
        sequence: rule.sequence,
    })
}

fn validate_var_visibility(
    rule_id: &str,
    vars: &[compiled::Var],
    patterns: &[compiled::Pattern],
    actions: &[compiled::Action],
    payloads: &std::collections::HashSet<String>,
) -> Result<(), Error> {
    let var_names = vars
        .iter()
        .map(|var| var.name.clone())
        .collect::<HashSet<_>>();

    for (pattern_index, pattern) in patterns.iter().enumerate() {
        let Some(condition) = pattern.condition.as_ref() else {
            continue;
        };
        let mut visible = payloads.clone();
        for previous in &patterns[..=pattern_index] {
            if previous.cardinality == crate::model::Cardinality::One {
                visible.insert(previous.binding.clone());
            }
        }
        let required = condition
            .predicates
            .iter()
            .flat_map(|predicate| match predicate {
                compiled::Predicate::Alpha(expr) | compiled::Predicate::Join(expr) => {
                    crate::expression::references(expr)
                }
            })
            .filter(|reference| var_names.contains(reference))
            .collect::<Vec<_>>();
        validate_var_dependencies(rule_id, vars, &required, &visible, &var_names)?;
    }

    if !actions.is_empty() {
        let mut visible = payloads.clone();
        for pattern in patterns {
            if pattern.cardinality == crate::model::Cardinality::One {
                visible.insert(pattern.binding.clone());
            }
        }
        let required = vars.iter().map(|var| var.name.clone()).collect::<Vec<_>>();
        validate_var_dependencies(rule_id, vars, &required, &visible, &var_names)?;
    }

    Ok(())
}

fn validate_var_dependencies(
    rule_id: &str,
    vars: &[compiled::Var],
    required: &[String],
    visible: &HashSet<String>,
    var_names: &HashSet<String>,
) -> Result<(), Error> {
    let by_name = vars
        .iter()
        .map(|var| (var.name.as_str(), var))
        .collect::<std::collections::HashMap<_, _>>();
    let mut queue = required.iter().cloned().collect::<VecDeque<_>>();
    let mut visited = HashSet::new();
    while let Some(name) = queue.pop_front() {
        if !visited.insert(name.clone()) {
            continue;
        }
        let Some(var) = by_name.get(name.as_str()) else {
            continue;
        };
        for reference in crate::expression::references(&var.value) {
            if var_names.contains(&reference) {
                queue.push_back(reference);
            } else if !visible.contains(&reference) {
                return Err(Error::new(
                    ErrorCode::UnknownPatternReference,
                    format!("var `{name}` references binding `{reference}` before it is visible"),
                )
                .with_rule_id(rule_id.to_owned()));
            }
        }
    }
    Ok(())
}

fn build_plan(compiled: Compiled) -> Plan {
    Plan::new(compiled)
}
