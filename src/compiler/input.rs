use std::collections::HashSet;

use serde::Deserialize;
use serde_json::Value;

use crate::error::{Error, ErrorCode, Phase};
use crate::limits::{Limits, resource_limit_error};
use crate::model::Raw;

use super::validation;

pub(super) fn validate(raw: &Raw, limits: &Limits) -> Result<(), Error> {
    if !raw.schema.is_current() {
        return Err(Error::new(
            ErrorCode::InvalidSchema,
            format!("unsupported schema version: {}", raw.schema.as_str()),
        )
        .at(Phase::Compile, "schemaVersion"));
    }

    if raw.id.trim().is_empty() {
        return Err(
            Error::new(ErrorCode::InvalidSchema, "rule set id is empty").at(Phase::Compile, "id")
        );
    }

    if raw.mode.as_deref().unwrap_or("stateless") != "stateless" {
        return Err(
            Error::new(ErrorCode::InvalidSchema, "only stateless mode is supported")
                .at(Phase::Compile, "mode"),
        );
    }

    if !raw.imports.is_empty() {
        return Err(
            Error::new(ErrorCode::InvalidSchema, "imports are not supported yet")
                .at(Phase::Compile, "imports"),
        );
    }

    check_counts(raw, limits)?;

    let mut rule_ids = HashSet::new();
    for (index, rule) in raw.rules.iter().enumerate() {
        if rule.id.trim().is_empty() {
            return Err(Error::new(ErrorCode::InvalidSchema, "rule id is empty")
                .at(Phase::Compile, format!("rules[{index}].id")));
        }
        if !rule_ids.insert(&rule.id) {
            return Err(Error::new(
                ErrorCode::DuplicateRuleId,
                format!("duplicate rule id: {}", rule.id),
            )
            .with_rule_id(rule.id.clone())
            .at(Phase::Compile, format!("rules[{index}].id")));
        }
    }

    for (index, rule) in raw.rules.iter().enumerate() {
        if rule.when.is_empty() {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("rule `{}` must contain at least one pattern", rule.id),
            )
            .with_rule_id(rule.id.clone())
            .at(Phase::Compile, format!("rules[{index}].when")));
        }
        if rule.vars.len() > limits.max_vars {
            return Err(
                resource_limit_error("vars", limits.max_vars, rule.vars.len())
                    .with_rule_id(rule.id.clone()),
            );
        }
        if rule.agenda_group.is_some()
            || rule.activation_group.is_some()
            || rule.no_loop == Some(true)
        {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("rule `{}` uses unsupported runtime options", rule.id),
            )
            .with_rule_id(rule.id.clone())
            .at(Phase::Compile, format!("rules[{index}]")));
        }
    }

    Ok(())
}

fn check_counts(raw: &Raw, limits: &Limits) -> Result<(), Error> {
    if raw.payloads.len() > limits.max_payloads {
        return Err(resource_limit_error(
            "payloads",
            limits.max_payloads,
            raw.payloads.len(),
        ));
    }

    if raw.rules.len() > limits.max_rules {
        return Err(resource_limit_error(
            "rules",
            limits.max_rules,
            raw.rules.len(),
        ));
    }
    let pattern_count = raw.rules.iter().try_fold(0usize, |count, rule| {
        count
            .checked_add(rule.when.len())
            .ok_or_else(|| resource_limit_error("patterns", limits.max_patterns, usize::MAX))
    })?;
    if pattern_count > limits.max_patterns {
        return Err(resource_limit_error(
            "patterns",
            limits.max_patterns,
            pattern_count,
        ));
    }
    let action_count = raw.rules.iter().try_fold(0usize, |count, rule| {
        count
            .checked_add(rule.then.len())
            .ok_or_else(|| resource_limit_error("actions", limits.max_actions, usize::MAX))
    })?;
    if action_count > limits.max_actions {
        return Err(resource_limit_error(
            "actions",
            limits.max_actions,
            action_count,
        ));
    }
    Ok(())
}

pub(super) fn deserialize<T: for<'de> Deserialize<'de>>(
    value: &Value,
    name: &str,
    rule_id: &str,
) -> Result<T, Error> {
    serde_json::from_value(value.clone())
        .map_err(|source| validation::schema(format!("invalid {name}: {source}"), rule_id))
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

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub(super) enum Action {
    Assign {
        target: String,
        value: String,
    },
    Event {
        #[serde(rename = "event")]
        name: String,
        #[serde(default, deserialize_with = "crate::model::raw::non_null")]
        payload: Option<Value>,
    },
    Invoke {
        name: String,
        #[serde(default, deserialize_with = "crate::model::raw::non_null")]
        args: Option<Value>,
    },
}
