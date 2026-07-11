use std::collections::HashSet;

use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::expression;
use crate::limits::Limits;
use crate::model::{compiled, typed};

use super::template;
use super::validation;

pub(super) fn compile_actions(
    rule: &typed::Rule,
    bindings: &HashSet<String>,
    limits: &Limits,
) -> Result<Vec<compiled::Action>, Error> {
    rule.actions
        .iter()
        .map(|action| compile_action(rule, action, bindings, limits))
        .collect()
}

fn compile_action(
    rule: &typed::Rule,
    action: &typed::Action,
    bindings: &HashSet<String>,
    limits: &Limits,
) -> Result<compiled::Action, Error> {
    match action {
        typed::Action::Assign { target, value } => {
            compile_assign_action(rule, target, value, bindings, limits)
        }
        typed::Action::Event { name, payload } => {
            compile_event_action(rule, name, payload.as_ref(), bindings, limits)
        }
        typed::Action::Invoke { name, args } => {
            compile_invoke_action(rule, name, args.as_ref(), bindings, limits)
        }
    }
}

fn compile_assign_action(
    rule: &typed::Rule,
    target: &str,
    source: &str,
    bindings: &HashSet<String>,
    limits: &Limits,
) -> Result<compiled::Action, Error> {
    validation::assign_target(target, bindings, &rule.id)?;
    let value =
        expression::parse(source, limits).map_err(|error| error.with_rule_id(rule.id.clone()))?;
    validation::references(
        &value,
        bindings,
        ErrorCode::UnknownExpressionReference,
        &rule.id,
    )?;

    Ok(compiled::Action::Assign {
        target: target.to_owned(),
        value,
    })
}

fn compile_event_action(
    rule: &typed::Rule,
    name: &str,
    payload: Option<&Value>,
    bindings: &HashSet<String>,
    limits: &Limits,
) -> Result<compiled::Action, Error> {
    let payload = payload
        .map(|payload| template::compile(payload, bindings, &rule.id, limits))
        .transpose()?;

    Ok(compiled::Action::Event {
        event: name.to_owned(),
        payload,
    })
}

fn compile_invoke_action(
    rule: &typed::Rule,
    name: &str,
    args: Option<&Value>,
    bindings: &HashSet<String>,
    limits: &Limits,
) -> Result<compiled::Action, Error> {
    let args = args
        .map(|args| template::compile(args, bindings, &rule.id, limits))
        .transpose()?;

    Ok(compiled::Action::Invoke {
        name: name.to_owned(),
        args,
    })
}
