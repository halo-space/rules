use serde_json::Value;

use crate::error::{Error, ErrorCode, Phase};
use crate::expression;
use crate::model::{Mode, Policy, Raw, Typed, raw, typed};

use super::{input, payloads, validation};

pub(super) fn normalize(raw: Raw, compiler: &super::Compiler) -> Result<Typed, Error> {
    let crate::model::Raw {
        schema: _,
        id,
        version,
        name,
        description,
        mode: _,
        policy,
        imports: _,
        payloads,
        rules: raw_rules,
        metadata,
    } = raw;
    let _ = (name, description, metadata);
    let policy =
        parse_policy(policy.as_deref()).map_err(|error| error.at(Phase::Compile, "policy"))?;
    let payloads = payloads::prepare(payloads, compiler)?;

    let rules = raw_rules
        .into_iter()
        .enumerate()
        .map(|(sequence, rule)| normalize_rule(rule, sequence))
        .collect::<Result<Vec<_>, Error>>()?;

    Ok(Typed {
        id,
        version,
        policy,
        payloads,
        rules,
    })
}

fn normalize_rule(rule: raw::Rule, sequence: usize) -> Result<typed::Rule, Error> {
    let raw::Rule {
        id,
        name,
        description,
        enabled,
        rank,
        agenda_group: _,
        activation_group: _,
        no_loop: _,
        vars,
        when,
        then,
        metadata,
    } = rule;
    let _ = (name, description, metadata);

    let when = when
        .iter()
        .enumerate()
        .map(|(index, pattern)| {
            normalize_pattern(pattern, &id).map_err(|error| {
                error.at(Phase::Compile, format!("rules[{sequence}].when[{index}]"))
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let vars = vars
        .into_iter()
        .map(|var| typed::Var {
            name: var.name,
            expression: var.expression,
        })
        .collect();
    let actions = then
        .iter()
        .enumerate()
        .map(|(index, action)| {
            normalize_action(action, &id).map_err(|error| {
                error.at(Phase::Compile, format!("rules[{sequence}].then[{index}]"))
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;

    Ok(typed::Rule {
        id,
        enabled: enabled.unwrap_or(true),
        rank: rank.unwrap_or_default(),
        sequence,
        when,
        actions,
        vars,
    })
}

fn parse_policy(policy: Option<&str>) -> Result<Policy, Error> {
    match policy.unwrap_or("all") {
        "all" => Ok(Policy::All),
        "first" => Ok(Policy::First),
        "priority" => Ok(Policy::Priority),
        "unique" => Ok(Policy::Unique),
        other => Err(Error::new(
            ErrorCode::InvalidSchema,
            format!("unknown policy: {other}"),
        )),
    }
}

fn normalize_pattern(value: &Value, rule_id: &str) -> Result<typed::Pattern, Error> {
    let pattern: input::Pattern = input::deserialize(value, "pattern", rule_id)?;
    if pattern.fact_type.trim().is_empty() {
        return Err(validation::schema("pattern has an empty type", rule_id));
    }
    if !expression::is_identifier(&pattern.binding) {
        return Err(validation::schema(
            format!("invalid pattern binding `{}`", pattern.binding),
            rule_id,
        ));
    }

    Ok(typed::Pattern {
        fact_type: pattern.fact_type,
        binding: pattern.binding,
        mode: parse_mode(pattern.mode.as_deref(), rule_id)?,
        where_expr: pattern.where_expr,
    })
}

fn normalize_action(value: &Value, rule_id: &str) -> Result<typed::Action, Error> {
    let action_type = value.get("type").and_then(Value::as_str).ok_or_else(|| {
        Error::new(ErrorCode::UnknownActionType, "action is missing `type`")
            .with_rule_id(rule_id.to_owned())
    })?;
    if !matches!(action_type, "assign" | "event" | "invoke") {
        return Err(Error::new(
            ErrorCode::UnknownActionType,
            format!("unknown action type `{action_type}`"),
        )
        .with_rule_id(rule_id.to_owned()));
    }

    let action: input::Action = input::deserialize(value, "action", rule_id)?;

    match action {
        input::Action::Assign { target, value } => Ok(typed::Action::Assign { target, value }),
        input::Action::Event { name, payload } => {
            validation::name(&name, "event", rule_id)?;
            validation::object(payload.as_ref(), "event payload", rule_id)?;
            Ok(typed::Action::Event { name, payload })
        }
        input::Action::Invoke { name, args } => {
            validation::name(&name, "invoke", rule_id)?;
            validation::object(args.as_ref(), "invoke args", rule_id)?;
            Ok(typed::Action::Invoke { name, args })
        }
    }
}

fn parse_mode(value: Option<&str>, rule_id: &str) -> Result<Mode, Error> {
    match value.unwrap_or("one") {
        "one" => Ok(Mode::One),
        "exists" => Ok(Mode::Exists),
        "not" => Ok(Mode::Not),
        other => Err(validation::schema(
            format!("unknown pattern mode `{other}`"),
            rule_id,
        )),
    }
}
