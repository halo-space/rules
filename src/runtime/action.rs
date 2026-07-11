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
) -> Result<(), Error> {
    match action {
        compiled::Action::Assign { target, value } => execute_assign(target, value, hit, ctx),
        compiled::Action::Event { event, payload } => {
            execute_event(event, payload.as_ref(), hit, ctx)
        }
        compiled::Action::Invoke { name, args } => execute_invoke(name, args.as_ref(), hit, ctx),
    }
}

fn execute_assign(
    target: &str,
    value: &crate::expression::Expr,
    hit: &Hit,
    ctx: &mut Context,
) -> Result<(), Error> {
    let (binding, path) = split_target(target)?;
    let handle = hit.bindings.get(binding).copied().ok_or_else(|| {
        Error::new(
            ErrorCode::ActionTargetNotFound,
            format!("target binding `{binding}` was not found"),
        )
    })?;

    let scope = bindings::scope(hit, ctx.memory())?;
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
    });

    Ok(())
}

fn execute_event(
    event: &str,
    payload: Option<&compiled::Template>,
    hit: &Hit,
    ctx: &mut Context,
) -> Result<(), Error> {
    let scope = bindings::scope(hit, ctx.memory())?;
    let payload = match payload {
        Some(payload) => template::render(payload, &scope)?,
        None => Value::Object(serde_json::Map::new()),
    };

    ctx.push_event(Event {
        name: event.to_owned(),
        payload,
    });

    Ok(())
}

fn execute_invoke(
    name: &str,
    args: Option<&compiled::Template>,
    hit: &Hit,
    ctx: &mut Context,
) -> Result<(), Error> {
    let scope = bindings::scope(hit, ctx.memory())?;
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
    });

    Ok(())
}

fn split_target(target: &str) -> Result<(&str, Vec<&str>), Error> {
    let mut parts = target.split('.');
    let Some(binding) = parts.next().filter(|binding| !binding.is_empty()) else {
        return Err(Error::new(
            ErrorCode::ActionTargetNotFound,
            "assign target must start with a binding name",
        ));
    };

    let mut path = parts.collect::<Vec<_>>();
    let targets_envelope = matches!(path.first(), Some(&"id" | &"type"));
    if path.first() == Some(&"data") {
        path.remove(0);
    }

    if path.is_empty() || targets_envelope {
        return Err(Error::new(
            ErrorCode::ActionTargetNotFound,
            format!("assign target `{target}` must point to fact data"),
        ));
    }

    Ok((binding, path))
}

fn assign_fact_path(fact: &mut Fact, path: &[&str], value: Value) -> Result<(), Error> {
    let mut current = &mut fact.data;

    if !current.is_object() {
        return Err(Error::new(
            ErrorCode::InvalidFact,
            "assign target fact data must be an object",
        ));
    }

    for segment in &path[..path.len() - 1] {
        let object = current.as_object_mut().ok_or_else(|| {
            Error::new(
                ErrorCode::ActionTargetNotFound,
                format!("target path segment `{segment}` is not an object"),
            )
        })?;

        current = object
            .entry((*segment).to_owned())
            .or_insert_with(|| Value::Object(serde_json::Map::new()));

        if !current.is_object() {
            return Err(Error::new(
                ErrorCode::ActionTargetNotFound,
                format!("target path segment `{segment}` is not an object"),
            ));
        }
    }

    let Some(last) = path.last() else {
        return Err(Error::new(
            ErrorCode::ActionTargetNotFound,
            "empty assign target",
        ));
    };
    let object = current
        .as_object_mut()
        .ok_or_else(|| Error::new(ErrorCode::ActionTargetNotFound, "target is not an object"))?;
    object.insert((*last).to_owned(), value);

    Ok(())
}
