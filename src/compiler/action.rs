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
    payloads: &HashSet<String>,
    vars: &HashSet<String>,
    limits: &Limits,
) -> Result<Vec<compiled::Action>, Error> {
    rule.actions
        .iter()
        .map(|action| compile_action(rule, action, bindings, payloads, vars, limits))
        .collect()
}

fn compile_action(
    rule: &typed::Rule,
    action: &typed::Action,
    bindings: &HashSet<String>,
    payloads: &HashSet<String>,
    vars: &HashSet<String>,
    limits: &Limits,
) -> Result<compiled::Action, Error> {
    match action {
        typed::Action::Assign { target, value } => {
            compile_assign_action(rule, target, value, bindings, payloads, vars, limits)
        }
        typed::Action::Event { name, payload } => compile_event_action(
            rule,
            name,
            payload.as_ref(),
            bindings,
            payloads,
            vars,
            limits,
        ),
        typed::Action::Invoke { name, args } => {
            compile_invoke_action(rule, name, args.as_ref(), bindings, payloads, vars, limits)
        }
    }
}

fn compile_assign_action(
    rule: &typed::Rule,
    target: &str,
    source: &str,
    bindings: &HashSet<String>,
    payloads: &HashSet<String>,
    vars: &HashSet<String>,
    limits: &Limits,
) -> Result<compiled::Action, Error> {
    validation::assign_target(target, bindings, &rule.id)?;
    let value =
        expression::parse(source, limits).map_err(|error| error.with_rule_id(rule.id.clone()))?;
    let mut references = bindings.clone();
    references.extend(payloads.iter().cloned());
    references.extend(vars.iter().cloned());
    validation::references(
        &value,
        &references,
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
    payloads: &HashSet<String>,
    vars: &HashSet<String>,
    limits: &Limits,
) -> Result<compiled::Action, Error> {
    let mut references = bindings.clone();
    references.extend(payloads.iter().cloned());
    references.extend(vars.iter().cloned());
    let payload = payload
        .map(|payload| template::compile(payload, &references, &rule.id, limits))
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
    payloads: &HashSet<String>,
    vars: &HashSet<String>,
    limits: &Limits,
) -> Result<compiled::Action, Error> {
    let mut references = bindings.clone();
    references.extend(payloads.iter().cloned());
    references.extend(vars.iter().cloned());
    let args = args
        .map(|args| template::compile(args, &references, &rule.id, limits))
        .transpose()?;

    Ok(compiled::Action::Invoke {
        name: name.to_owned(),
        args,
    })
}
