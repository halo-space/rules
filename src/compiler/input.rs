use std::collections::HashSet;

use serde::Deserialize;
use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::model::Raw;

use super::validation;

pub(super) fn validate(raw: &Raw) -> Result<(), Error> {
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

    if !raw.imports.is_empty() || !raw.globals.is_empty() {
        return Err(Error::new(
            ErrorCode::InvalidSchema,
            "imports and globals are not supported yet",
        ));
    }

    let mut rule_ids = HashSet::new();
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
        if rule.agenda_group.is_some()
            || rule.activation_group.is_some()
            || rule.no_loop == Some(true)
            || !rule.local_params.is_empty()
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
