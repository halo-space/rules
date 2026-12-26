use std::collections::HashSet;

use serde::{Deserialize, de::IgnoredAny};
use serde_json::Value;

use crate::Error;
use crate::error::{Code, Phase};
use crate::limits::{Compile, resource_limit_error};
use crate::model::Raw;

pub(super) fn validate(raw: &Raw, limits: &Compile) -> Result<(), Error> {
    if !raw.schema.is_current() {
        return Err(Error::new(
            Code::InvalidSchema,
            format!("unsupported schema version: {}", raw.schema.as_str()),
        )
        .at(Phase::Compile, "schemaVersion"));
    }

    if raw.id.trim().is_empty() {
        return Err(
            Error::new(Code::InvalidSchema, "rule set id is empty").at(Phase::Compile, "id")
        );
    }

    if raw.mode.as_deref().unwrap_or("stateless") != "stateless" {
        return Err(
            Error::new(Code::InvalidSchema, "only stateless mode is supported")
                .at(Phase::Compile, "mode"),
        );
    }

    if !raw.imports.is_empty() {
        return Err(
            Error::new(Code::InvalidSchema, "imports are not supported yet")
                .at(Phase::Compile, "imports"),
        );
    }

    check_counts(raw, limits)?;

    let mut rule_ids = HashSet::new();
    for (index, rule) in raw.rules.iter().enumerate() {
        if rule.id.trim().is_empty() {
            return Err(Error::new(Code::InvalidSchema, "rule id is empty")
                .at(Phase::Compile, format!("rules[{index}].id")));
        }
        if !rule_ids.insert(&rule.id) {
            return Err(Error::new(
                Code::DuplicateRuleId,
                format!("duplicate rule id: {}", rule.id),
            )
            .with_rule_id(rule.id.clone())
            .at(Phase::Compile, format!("rules[{index}].id")));
        }
    }

    for (index, rule) in raw.rules.iter().enumerate() {
        if rule.when.is_empty() {
            return Err(Error::new(
                Code::InvalidSchema,
                format!("rule `{}` must contain at least one pattern", rule.id),
            )
            .with_rule_id(rule.id.clone())
            .at(Phase::Compile, format!("rules[{index}].when")));
        }
        if rule.vars.len() > limits.max_vars {
            return Err(
                resource_limit_error("vars", limits.max_vars, rule.vars.len())
                    .with_rule_id(rule.id.clone())
                    .at(
                        Phase::Compile,
                        format!("rules[{index}].vars[{}]", limits.max_vars),
                    ),
            );
        }
        let unsupported = [
            ("agendaGroup", rule.agenda_group.is_some()),
            ("activationGroup", rule.activation_group.is_some()),
            ("noLoop", rule.no_loop == Some(true)),
        ];
        if let Some((field, _)) = unsupported.into_iter().find(|(_, set)| *set) {
            return Err(Error::new(
                Code::InvalidSchema,
                format!("rule `{}` uses unsupported runtime options", rule.id),
            )
            .with_rule_id(rule.id.clone())
            .at(Phase::Compile, format!("rules[{index}].{field}")));
        }
    }

    Ok(())
}

fn check_counts(raw: &Raw, limits: &Compile) -> Result<(), Error> {
    if raw.payloads.len() > limits.max_payloads {
        return Err(
            resource_limit_error("payloads", limits.max_payloads, raw.payloads.len())
                .at(Phase::Compile, format!("payloads[{}]", limits.max_payloads)),
        );
    }
    if raw.rules.len() > limits.max_rules {
        return Err(
            resource_limit_error("rules", limits.max_rules, raw.rules.len())
                .at(Phase::Compile, format!("rules[{}]", limits.max_rules)),
        );
    }
    check_items(raw, "patterns", limits.max_patterns, "when", |r| {
        r.when.len()
    })?;
    check_items(raw, "actions", limits.max_actions, "then", |r| r.then.len())
}

fn check_items(
    raw: &Raw,
    name: &'static str,
    max: usize,
    field: &str,
    count: impl Fn(&crate::model::raw::Rule) -> usize,
) -> Result<(), Error> {
    let mut total = 0usize;
    let mut first = None;
    for (index, rule) in raw.rules.iter().enumerate() {
        let len = count(rule);
        if total <= max && len > max - total {
            first = Some((index, max - total));
        }
        total = total
            .checked_add(len)
            .ok_or_else(|| resource_limit_error(name, max, usize::MAX))?;
    }
    if let Some((index, offset)) = first {
        return Err(resource_limit_error(name, max, total)
            .with_rule_id(&raw.rules[index].id)
            .at(Phase::Compile, format!("rules[{index}].{field}[{offset}]")));
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Pattern {
    #[serde(rename = "type")]
    pub fact_type: String,
    #[serde(rename = "as")]
    pub binding: String,
    #[serde(rename = "where")]
    #[serde(default, deserialize_with = "crate::model::raw::non_null")]
    pub where_expr: Option<String>,
    #[serde(default, deserialize_with = "crate::model::raw::non_null")]
    pub mode: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Assign {
    #[serde(rename = "type")]
    _tag: IgnoredAny,
    pub target: String,
    pub value: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Event {
    #[serde(rename = "type")]
    _tag: IgnoredAny,
    #[serde(rename = "event")]
    pub name: String,
    #[serde(default, deserialize_with = "crate::model::raw::non_null")]
    pub payload: Option<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Invoke {
    #[serde(rename = "type")]
    _tag: IgnoredAny,
    pub name: String,
    #[serde(default, deserialize_with = "crate::model::raw::non_null")]
    pub args: Option<Value>,
}
