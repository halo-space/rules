use std::collections::HashMap;

use serde_json::Value;

use crate::error::{Code, Error, Phase};
use crate::model::{Compiled, Plan, Raw, Typed, compiled, typed};

use super::Compiler;
use super::names::Names;
use super::{action, condition, input, normalize, vars};

pub(crate) fn parse_json(input: &str) -> Result<Value, Error> {
    crate::json::parse(input)
        .map_err(|source| {
            if source.classify() == serde_json::error::Category::Data {
                Error::new(
                    Code::InvalidSchema,
                    format!("invalid JSON Rule IR schema: {source}"),
                )
            } else {
                Error::new(Code::InvalidJson, format!("invalid JSON Rule IR: {source}"))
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
            Code::InvalidSchema,
            format!("invalid JSON Rule IR schema: {source}"),
        )
    })
}

fn compile(typed: Typed, compiler: &Compiler) -> Result<Compiled, Error> {
    let mut rules = Vec::new();
    let mut disabled = Vec::new();
    for rule in typed.rules {
        let entry = compile_entry(&rule, compiler, &typed.payloads.values).map_err(|error| {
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
    payloads: &HashMap<String, Value>,
) -> Result<compiled::Rule, Error> {
    let vars = vars::compile(rule, payloads, compiler)?;
    let declared = vars.iter().map(|var| var.name.as_str()).collect();
    let (when, bindings) = condition::compile(rule, compiler, payloads, &declared)?;
    let exposed = vars::visible(&vars, &when, payloads)?;
    let names = Names {
        payloads,
        bindings: &bindings,
        vars: &exposed,
    };
    let actions = action::compile(rule, &names, compiler)?;

    Ok(compiled::Rule {
        when,
        actions,
        vars,
        id: rule.id.clone(),
        rank: rule.rank,
        sequence: rule.sequence,
    })
}
