use std::collections::HashSet;

use serde_json::Value;

use super::Compiler;
use crate::error::{Error, ErrorCode, Phase};
use crate::model::{Compiled, Plan, Raw, Typed, compiled, typed};

use super::{action, condition, input, normalize, vars};

pub(crate) fn parse_json(input: &str) -> Result<Value, Error> {
    crate::json::parse(input)
        .map_err(|source| {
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
        .map_err(|error| error.at(Phase::Compile, "$"))
}

pub(crate) fn from_value(value: Value, compiler: &Compiler) -> Result<Plan, Error> {
    let raw = deserialize(value).map_err(|error| error.at(Phase::Compile, "$"))?;
    input::validate(&raw, &compiler.limits).map_err(|error| error.at(Phase::Compile, "$"))?;
    let typed = normalize::normalize(raw, compiler)?;
    compile(typed, compiler).map(Plan::new)
}

fn deserialize(value: Value) -> Result<Raw, Error> {
    serde_json::from_value(value).map_err(|source| {
        Error::new(
            ErrorCode::InvalidSchema,
            format!("invalid JSON Rule IR schema: {source}"),
        )
    })
}

fn compile(typed: Typed, compiler: &Compiler) -> Result<Compiled, Error> {
    let payload_names = typed
        .payloads
        .values
        .keys()
        .cloned()
        .collect::<HashSet<_>>();
    let mut rules = Vec::new();
    let mut disabled = Vec::new();
    for rule in typed.rules {
        let entry = compile_entry(&rule, compiler, &payload_names).map_err(|error| {
            error
                .with_rule_id(rule.id.clone())
                .at(Phase::Compile, format!("rules[{}]", rule.sequence))
        })?;
        if rule.enabled {
            rules.push(entry);
        } else {
            disabled.push(compiled::Disabled {
                id: entry.id,
                index: entry.sequence,
                rank: entry.rank,
            });
        }
    }
    Ok(Compiled {
        id: typed.id,
        version: typed.version,
        policy: typed.policy,
        payloads: typed.payloads,
        rules,
        disabled,
    })
}

fn compile_entry(
    rule: &typed::Rule,
    compiler: &Compiler,
    payload_names: &HashSet<String>,
) -> Result<compiled::Rule, Error> {
    let vars = vars::compile(rule, payload_names, compiler)?;
    let names = vars.iter().map(|var| var.name.clone()).collect();
    let (when, bindings) = condition::compile(rule, compiler, payload_names, &names)?;
    let exposed = vars::visible(&vars, &when, payload_names)?;
    let actions = action::compile(rule, &bindings, payload_names, &exposed, compiler)?;

    Ok(compiled::Rule {
        when,
        actions,
        vars,
        id: rule.id.clone(),
        rank: rule.rank,
        sequence: rule.sequence,
    })
}
