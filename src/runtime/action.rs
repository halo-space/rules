use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::expression::evaluate;
use crate::model::{Event, Fact, Invocation, UpdatedFact, compiled};

use super::bindings;
use super::context::Context;
use super::hit::Hit;
use super::template;

pub(super) fn execute(
    action: &compiled::Action,
    hit: &Hit,
    ctx: &mut Context,
    vars: &[compiled::Var],
) -> Result<(), Error> {
    match action {
        compiled::Action::Assign { target, value } => execute_assign(target, value, hit, ctx, vars),
        compiled::Action::Event { event, payload } => {
            execute_event(event, payload.as_ref(), hit, ctx, vars)
        }
        compiled::Action::Invoke { name, args } => {
            execute_invoke(name, args.as_ref(), hit, ctx, vars)
        }
    }
}

fn execute_assign(
    target: &str,
    value: &crate::expression::Expr,
    hit: &Hit,
    ctx: &mut Context,
    vars: &[compiled::Var],
) -> Result<(), Error> {
    let (binding, path) = split_target(target)?;
    let handle = hit.bindings.get(binding).copied().ok_or_else(|| {
        Error::new(
            ErrorCode::ActionTargetNotFound,
            format!("target binding `{binding}` was not found"),
        )
    })?;

    let scope = bindings::scope(hit, ctx.memory(), ctx.payloads(), vars)?;
    let value = evaluate(value, &scope)?;
    let (fact_type, fact_id) = {
        let fact = ctx.fact_mut(handle).ok_or_else(|| {
            Error::new(ErrorCode::ActionTargetNotFound, "target fact was not found")
        })?;

        assign_fact_path(fact, &path, value.clone())?;
        (fact.fact_type.clone(), fact.id.clone())
    };

    ctx.push_updated_fact(UpdatedFact {
        fact_type,
        id: fact_id,
        path: target.to_owned(),
        value,
    })?;

    Ok(())
}

fn execute_event(
    event: &str,
    payload: Option<&compiled::Template>,
    hit: &Hit,
    ctx: &mut Context,
    vars: &[compiled::Var],
) -> Result<(), Error> {
    let scope = bindings::scope(hit, ctx.memory(), ctx.payloads(), vars)?;
    let payload = match payload {
        Some(payload) => template::render(payload, &scope)?,
        None => Value::Object(serde_json::Map::new()),
    };

    ctx.push_event(Event {
        name: event.to_owned(),
        payload,
    })?;

    Ok(())
}

fn execute_invoke(
    name: &str,
    args: Option<&compiled::Template>,
    hit: &Hit,
    ctx: &mut Context,
    vars: &[compiled::Var],
) -> Result<(), Error> {
    let scope = bindings::scope(hit, ctx.memory(), ctx.payloads(), vars)?;
    let args = match args {
        Some(args) => template::render(args, &scope)?,
        None => Value::Object(serde_json::Map::new()),
    };
    let bindings = bindings::facts(hit, ctx.memory())?;
    ctx.push_invocation(Invocation {
        name: name.to_owned(),
        args,
        rule_id: hit.rule_id.clone(),
        bindings,
    })?;

    Ok(())
}

#[derive(Debug)]
enum TargetSegment {
    Field(String),
    Index(usize),
}

fn split_target(target: &str) -> Result<(&str, Vec<TargetSegment>), Error> {
    let (binding, rest) = target.split_once('.').ok_or_else(|| {
        Error::new(
            ErrorCode::ActionTargetNotFound,
            "assign target must start with a binding name",
        )
    })?;
    if binding.is_empty() {
        return Err(Error::new(
            ErrorCode::ActionTargetNotFound,
            format!("assign target `{target}` must point to fact data"),
        ));
    }
    let mut path = Vec::new();
    for part in rest.split('.') {
        if part.is_empty() {
            return Err(Error::new(
                ErrorCode::ActionTargetNotFound,
                "empty target segment",
            ));
        }
        if let Some((field, index)) = part.split_once('[') {
            if !field.is_empty() {
                path.push(TargetSegment::Field(field.to_owned()));
            }
            let index = index
                .strip_suffix(']')
                .and_then(|value| value.parse().ok())
                .ok_or_else(|| {
                    Error::new(ErrorCode::ActionTargetNotFound, "invalid array index")
                })?;
            path.push(TargetSegment::Index(index));
        } else {
            path.push(TargetSegment::Field(part.to_owned()));
        }
    }
    if matches!(path.first(), Some(TargetSegment::Field(field)) if field == "id" || field == "type")
    {
        return Err(Error::new(
            ErrorCode::ActionTargetNotFound,
            "fact envelope identity is read-only",
        ));
    }
    if matches!(path.first(), Some(TargetSegment::Field(field)) if field == "data") {
        path.remove(0);
    }
    if path.is_empty() {
        return Err(Error::new(
            ErrorCode::ActionTargetNotFound,
            "empty assign target",
        ));
    }
    Ok((binding, path))
}

fn assign_fact_path(fact: &mut Fact, path: &[TargetSegment], value: Value) -> Result<(), Error> {
    let mut current = &mut fact.data;

    if !current.is_object() {
        return Err(Error::new(
            ErrorCode::InvalidFact,
            "assign target fact data must be an object",
        ));
    }

    for segment in &path[..path.len() - 1] {
        current = match segment {
            TargetSegment::Field(field) => current
                .as_object_mut()
                .and_then(|object| object.get_mut(field)),
            TargetSegment::Index(index) => current
                .as_array_mut()
                .and_then(|array| array.get_mut(*index)),
        }
        .ok_or_else(|| {
            Error::new(
                ErrorCode::ActionTargetNotFound,
                "target path segment does not exist",
            )
        })?;
    }

    let Some(last) = path.last() else {
        return Err(Error::new(
            ErrorCode::ActionTargetNotFound,
            "empty assign target",
        ));
    };
    match last {
        TargetSegment::Field(field) => {
            let object = current.as_object_mut().ok_or_else(|| {
                Error::new(ErrorCode::ActionTargetNotFound, "target is not an object")
            })?;
            object.insert(field.clone(), value);
        }
        TargetSegment::Index(index) => {
            let slot = current
                .as_array_mut()
                .and_then(|array| array.get_mut(*index))
                .ok_or_else(|| {
                    Error::new(
                        ErrorCode::ActionTargetNotFound,
                        "target array index does not exist",
                    )
                })?;
            *slot = value;
        }
    }

    Ok(())
}
