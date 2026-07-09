use std::collections::HashSet;

use crate::error::{Error, ErrorCode};
use crate::expression;
use crate::model::{Compiled, CompiledAction, CompiledPattern, Plan, Raw, Typed};

pub(crate) fn from_json(input: &str) -> Result<Plan, Error> {
    let raw = parse_json(input)?;
    let typed = normalize(raw)?;
    let typed = validate(typed)?;
    let compiled = compile(typed)?;

    Ok(build_plan(compiled))
}

fn parse_json(input: &str) -> Result<Raw, Error> {
    serde_json::from_str(input).map_err(|source| {
        Error::new(
            ErrorCode::JsonInvalid,
            format!("invalid JSON Rule IR: {source}"),
        )
    })
}

fn normalize(raw: Raw) -> Result<Typed, Error> {
    let id = raw.id;
    let version = raw.version;
    let mode = raw.mode.unwrap_or_else(|| "stateless".to_owned());
    let hit_policy = raw.hit_policy.unwrap_or_else(|| "all".to_owned());

    let rules = raw
        .rules
        .into_iter()
        .enumerate()
        .map(|(sequence, rule)| {
            Ok(crate::model::TypedRule {
                id: rule.id,
                name: rule.name,
                salience: rule.salience.unwrap_or_default(),
                sequence,
                when: rule.when.unwrap_or_default(),
                then: rule.then.unwrap_or_default(),
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;

    Ok(Typed {
        schema_version: raw.schema_version,
        id,
        version,
        mode,
        hit_policy,
        rules,
    })
}

fn validate(typed: Typed) -> Result<Typed, Error> {
    let mut ids = HashSet::new();

    validate_hit_policy(&typed.hit_policy)?;

    for rule in &typed.rules {
        if !ids.insert(rule.id.clone()) {
            return Err(Error::new(
                ErrorCode::RuleDuplicatedId,
                format!("duplicated rule id: {}", rule.id),
            )
            .with_rule_id(rule.id.clone()));
        }
    }

    Ok(typed)
}

fn validate_hit_policy(hit_policy: &str) -> Result<(), Error> {
    match hit_policy {
        "all" | "first" | "priority" | "unique" => Ok(()),
        other => Err(Error::new(
            ErrorCode::SchemaInvalid,
            format!("unknown hit policy: {other}"),
        )),
    }
}

fn compile(typed: Typed) -> Result<Compiled, Error> {
    Ok(Compiled {
        schema_version: typed.schema_version,
        id: typed.id,
        version: typed.version,
        mode: typed.mode,
        hit_policy: typed.hit_policy,
        rules: typed
            .rules
            .into_iter()
            .map(|rule| {
                Ok(crate::model::CompiledRule {
                    when: compile_patterns(&rule)?,
                    actions: compile_actions(&rule)?,
                    id: rule.id,
                    name: rule.name,
                    salience: rule.salience,
                    sequence: rule.sequence,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?,
    })
}

fn compile_patterns(rule: &crate::model::TypedRule) -> Result<Vec<CompiledPattern>, Error> {
    let mut bindings = HashSet::new();
    let patterns = rule
        .when
        .iter()
        .map(|pattern| compile_pattern(rule, pattern))
        .collect::<Result<Vec<_>, Error>>()?;

    for pattern in &patterns {
        if !bindings.insert(pattern.binding.clone()) {
            return Err(Error::new(
                ErrorCode::PatternDuplicatedBinding,
                format!(
                    "duplicated pattern binding `{}` in rule `{}`",
                    pattern.binding, rule.id
                ),
            )
            .with_rule_id(rule.id.clone()));
        }
    }

    Ok(patterns)
}

fn compile_actions(rule: &crate::model::TypedRule) -> Result<Vec<CompiledAction>, Error> {
    rule.then
        .iter()
        .map(|action| compile_action(rule, action))
        .collect()
}

fn compile_action(
    rule: &crate::model::TypedRule,
    action: &serde_json::Value,
) -> Result<CompiledAction, Error> {
    let action_type = action
        .get("type")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| {
            Error::new(
                ErrorCode::ActionUnknownType,
                format!("action in rule `{}` is missing `type`", rule.id),
            )
            .with_rule_id(rule.id.clone())
        })?;

    match action_type {
        "assign" => compile_assign_action(rule, action),
        "event" => compile_event_action(rule, action),
        "invoke" => compile_invoke_action(rule, action),
        other => Err(Error::new(
            ErrorCode::ActionUnknownType,
            format!("unknown action type `{other}` in rule `{}`", rule.id),
        )
        .with_rule_id(rule.id.clone())),
    }
}

fn compile_assign_action(
    rule: &crate::model::TypedRule,
    action: &serde_json::Value,
) -> Result<CompiledAction, Error> {
    let target = required_action_string(rule, action, "target")?;
    let value = required_action_string(rule, action, "value")?;
    let value = expression::parse(&value).map_err(|error| error.with_rule_id(rule.id.clone()))?;

    Ok(CompiledAction::Assign { target, value })
}

fn compile_event_action(
    rule: &crate::model::TypedRule,
    action: &serde_json::Value,
) -> Result<CompiledAction, Error> {
    let event = required_action_string(rule, action, "event")?;
    let payload = action.get("payload").cloned();

    Ok(CompiledAction::Event { event, payload })
}

fn compile_invoke_action(
    rule: &crate::model::TypedRule,
    action: &serde_json::Value,
) -> Result<CompiledAction, Error> {
    let name = required_action_string(rule, action, "name")?;
    let args = action.get("args").cloned();

    Ok(CompiledAction::Invoke { name, args })
}

fn required_action_string(
    rule: &crate::model::TypedRule,
    action: &serde_json::Value,
    field: &str,
) -> Result<String, Error> {
    action
        .get(field)
        .and_then(serde_json::Value::as_str)
        .map(ToOwned::to_owned)
        .ok_or_else(|| {
            Error::new(
                ErrorCode::SchemaInvalid,
                format!("action in rule `{}` is missing `{field}`", rule.id),
            )
            .with_rule_id(rule.id.clone())
        })
}

fn compile_pattern(
    rule: &crate::model::TypedRule,
    pattern: &serde_json::Value,
) -> Result<CompiledPattern, Error> {
    let fact_type = pattern
        .get("type")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| {
            Error::new(
                ErrorCode::SchemaInvalid,
                format!("pattern in rule `{}` is missing `type`", rule.id),
            )
            .with_rule_id(rule.id.clone())
        })?
        .to_owned();

    let binding = pattern
        .get("as")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| {
            Error::new(
                ErrorCode::SchemaInvalid,
                format!("pattern in rule `{}` is missing `as`", rule.id),
            )
            .with_rule_id(rule.id.clone())
        })?
        .to_owned();

    let where_expr = pattern
        .get("where")
        .and_then(serde_json::Value::as_str)
        .map(expression::parse)
        .transpose()
        .map_err(|error| error.with_rule_id(rule.id.clone()))?;

    Ok(CompiledPattern {
        fact_type,
        binding,
        where_expr,
    })
}

fn build_plan(compiled: Compiled) -> Plan {
    Plan::new(compiled)
}
