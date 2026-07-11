mod action;
mod condition;
mod input;
mod json;
mod normalize;
mod template;
mod validation;

#[cfg(test)]
mod tests;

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
    input::validate(&raw)?;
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
    let rules = typed
        .rules
        .into_iter()
        .map(|rule| {
            let enabled = rule.enabled;
            compile_entry(rule, limits).map(|compiled| (enabled, compiled))
        })
        .collect::<Result<Vec<_>, Error>>()?
        .into_iter()
        .filter_map(|(enabled, rule)| enabled.then_some(rule))
        .collect();

    Ok(Compiled {
        id: typed.id,
        version: typed.version,
        hit_policy: typed.hit_policy,
        rules,
    })
}

fn compile_entry(rule: typed::Rule, limits: &Limits) -> Result<compiled::Rule, Error> {
    let (when, bindings) = condition::compile_patterns(&rule, limits)?;
    let actions = action::compile_actions(&rule, &bindings, limits)?;

    Ok(compiled::Rule {
        when,
        actions,
        id: rule.id,
        salience: rule.salience,
        sequence: rule.sequence,
    })
}

fn build_plan(compiled: Compiled) -> Plan {
    Plan::new(compiled)
}
