use std::collections::HashMap;

use serde_json::Value;

use crate::Error;
use crate::error::Phase;
use crate::model::{Compiled, Plan, Typed, compiled, typed};

use super::Compiler;
use super::names::Names;
use super::{action, condition, input, normalize, schema, vars};

pub(super) fn from_value(value: Value, compiler: &Compiler) -> Result<Plan, Error> {
    let raw = schema::read(&value)?;
    drop(value);
    input::validate(&raw, &compiler.limits.compile)
        .map_err(|error| error.at(Phase::Compile, "$"))?;
    let typed = normalize::normalize(raw, compiler)?;
    compile(typed, compiler).map(Plan::new)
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
                id: rule.id,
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
    let declared = vars.iter().map(|var| var.name.as_ref()).collect();
    let (when, bindings) = condition::compile(rule, compiler, payloads, &declared)?;
    let exposed = vars::visible(&vars, &when, payloads)?;
    let names = Names {
        payloads,
        bindings: &bindings,
        vars: &exposed,
    };
    let actions = action::compile(rule, &names, compiler)?;

    let entry = compiled::Rule {
        when,
        actions,
        vars: compiled::Vars::bind(vars),
        id: rule.id.as_str().into(),
        rank: rule.rank,
        sequence: rule.sequence,
    };
    if !compiler.fields.is_empty() {
        crate::inspect::check::rule(&entry, &compiler.fields, payloads)?;
    }
    Ok(entry)
}
