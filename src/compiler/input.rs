use std::collections::HashSet;

use serde::Deserialize;
use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::limits::{Limits, resource_limit_error};
use crate::model::Raw;

use super::validation;

pub(super) fn validate(raw: &Raw, limits: &Limits) -> Result<(), Error> {
    if raw.schema_version != "1.0" {
        return Err(Error::new(
            ErrorCode::InvalidSchema,
            format!("unsupported schema version: {}", raw.schema_version),
        ));
    }

    if raw.id.trim().is_empty() {
        return Err(Error::new(ErrorCode::InvalidSchema, "rule set id is empty"));
    }

    if raw.mode.as_deref().unwrap_or("stateless") != "stateless" {
        return Err(Error::new(
            ErrorCode::InvalidSchema,
            "only stateless mode is supported",
        ));
    }

    if !raw.imports.is_empty() {
        return Err(Error::new(
            ErrorCode::InvalidSchema,
            "imports are not supported yet",
        ));
    }

    validate_payloads(raw, limits)?;

    let mut rule_ids = HashSet::new();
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
    for rule in &raw.rules {
        if rule.id.trim().is_empty() {
            return Err(Error::new(ErrorCode::InvalidSchema, "rule id is empty"));
        }
        if !rule_ids.insert(&rule.id) {
            return Err(Error::new(
                ErrorCode::DuplicateRuleId,
                format!("duplicate rule id: {}", rule.id),
            )
            .with_rule_id(rule.id.clone()));
        }
    }

    for rule in &raw.rules {
        if rule.when.is_empty() {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("rule `{}` must contain at least one pattern", rule.id),
            )
            .with_rule_id(rule.id.clone()));
        }
        validate_vars(rule, raw, limits)?;
        if rule.agenda_group.is_some()
            || rule.activation_group.is_some()
            || rule.no_loop == Some(true)
        {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("rule `{}` uses unsupported runtime options", rule.id),
            )
            .with_rule_id(rule.id.clone()));
        }
    }

    Ok(())
}

fn validate_vars(rule: &crate::model::raw::Rule, raw: &Raw, limits: &Limits) -> Result<(), Error> {
    if rule.vars.len() > limits.max_vars {
        return Err(
            resource_limit_error("vars", limits.max_vars, rule.vars.len())
                .with_rule_id(rule.id.clone()),
        );
    }
    let payload_names = raw
        .payloads
        .iter()
        .map(|payload| payload.name.as_str())
        .collect::<HashSet<_>>();
    let mut names = HashSet::new();
    for var in &rule.vars {
        if !crate::expression::is_identifier(&var.name) {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("invalid var name `{}`", var.name),
            )
            .with_rule_id(rule.id.clone()));
        }
        if payload_names.contains(var.name.as_str()) || !names.insert(var.name.as_str()) {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("var name conflicts or is duplicated: {}", var.name),
            )
            .with_rule_id(rule.id.clone()));
        }
        if var.expression.trim().is_empty() {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("var `{}` has an empty expression", var.name),
            )
            .with_rule_id(rule.id.clone()));
        }
    }
    Ok(())
}

fn validate_payloads(raw: &Raw, limits: &Limits) -> Result<(), Error> {
    if raw.payloads.len() > limits.max_payloads {
        return Err(resource_limit_error(
            "payloads",
            limits.max_payloads,
            raw.payloads.len(),
        ));
    }
    let mut names = HashSet::new();
    for payload in &raw.payloads {
        if !crate::expression::is_identifier(&payload.name) {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("invalid payload name `{}`", payload.name),
            ));
        }
        if !names.insert(&payload.name) {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("duplicate payload name: {}", payload.name),
            ));
        }
        if payload.value.is_some() == payload.expression.is_some() {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!(
                    "payload `{}` must provide exactly one of value or expression",
                    payload.name
                ),
            ));
        }
        if let Some(type_name) = &payload.type_name
            && !matches!(
                type_name.as_str(),
                "string" | "number" | "boolean" | "object" | "array" | "null"
            )
        {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("unknown payload type `{type_name}`"),
            ));
        }
    }

    let all_names = raw
        .payloads
        .iter()
        .map(|payload| payload.name.as_str())
        .collect::<HashSet<_>>();
    for payload in &raw.payloads {
        if let Some(expression) = payload.expression.as_deref() {
            let expr = crate::expression::parse(expression, limits)?;
            let references = crate::expression::references(&expr);
            let earlier = raw
                .payloads
                .iter()
                .take_while(|candidate| candidate.name != payload.name)
                .map(|candidate| candidate.name.as_str())
                .collect::<HashSet<_>>();
            if references
                .iter()
                .any(|name| !all_names.contains(name.as_str()) || !earlier.contains(name.as_str()))
            {
                return Err(Error::new(
                    ErrorCode::UnknownPatternReference,
                    format!(
                        "payload `{}` references an undeclared or later payload",
                        payload.name
                    ),
                ));
            }
        }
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
    pub cardinality: Option<String>,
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
