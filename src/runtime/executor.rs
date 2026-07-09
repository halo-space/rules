use serde_json::Value;

use crate::action::Actions;
use crate::error::{Error, ErrorCode};
use crate::expression::{Scope, evaluate, parse};
use crate::model::{Compiled, CompiledAction, Event, Fact, Invocation, Matched, UpdatedFact};

use super::context::Context;
use super::hit::Hit;
use super::matcher::fact_to_value;

pub(crate) fn execute(
    compiled: &Compiled,
    hits: &[Hit],
    mut ctx: Context,
    actions: &Actions,
) -> Result<Context, Error> {
    for hit in hits {
        ctx.push_matched(Matched {
            rule_id: hit.rule_id.clone(),
        });

        let Some(rule) = compiled.rules.get(hit.rule_index) else {
            continue;
        };

        for action in &rule.actions {
            execute_action(action, hit, &mut ctx, actions)?;
        }
    }

    Ok(ctx)
}

fn execute_action(
    action: &CompiledAction,
    hit: &Hit,
    ctx: &mut Context,
    actions: &Actions,
) -> Result<(), Error> {
    match action {
        CompiledAction::Assign { target, value } => execute_assign(target, value, hit, ctx),
        CompiledAction::Event { event, payload } => {
            execute_event(event, payload.as_ref(), hit, ctx)
        }
        CompiledAction::Invoke { name, args } => {
            execute_invoke(name, args.as_ref(), hit, ctx, actions)
        }
    }
}

fn execute_assign(
    target: &str,
    value: &crate::expression::Expr,
    hit: &Hit,
    ctx: &mut Context,
) -> Result<(), Error> {
    let (binding, path) = split_target(target)?;
    let fact_index = hit.bindings.get(binding).copied().ok_or_else(|| {
        Error::new(
            ErrorCode::ActionTargetNotFound,
            format!("target binding `{binding}` was not found"),
        )
    })?;

    let scope = build_scope(hit, ctx.facts());
    let value = evaluate(value, &scope)?;
    let (fact_type, fact_id) = {
        let fact = ctx.facts_mut().get_mut(fact_index).ok_or_else(|| {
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
    payload: Option<&Value>,
    hit: &Hit,
    ctx: &mut Context,
) -> Result<(), Error> {
    let scope = build_scope(hit, ctx.facts());
    let payload = match payload {
        Some(payload) => render_template_value(payload, &scope)?,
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
    args: Option<&Value>,
    hit: &Hit,
    ctx: &mut Context,
    actions: &Actions,
) -> Result<(), Error> {
    let Some(handler) = actions.get(name) else {
        return Err(Error::new(
            ErrorCode::InvokeActionNotRegistered,
            format!("invoke action `{name}` is not registered"),
        ));
    };

    let scope = build_scope(hit, ctx.facts());
    let args = match args {
        Some(args) => render_template_value(args, &scope)?,
        None => Value::Object(serde_json::Map::new()),
    };
    let output = handler(&args)?;

    ctx.push_invocation(Invocation {
        name: name.to_owned(),
        output,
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
    if path.first() == Some(&"data") {
        path.remove(0);
    }

    if path.is_empty() || matches!(path.first(), Some(&"id" | &"type")) {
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
        *current = Value::Object(serde_json::Map::new());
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

fn render_template_value(value: &Value, scope: &Scope) -> Result<Value, Error> {
    match value {
        Value::String(value) => render_template_string(value, scope),
        Value::Array(values) => values
            .iter()
            .map(|value| render_template_value(value, scope))
            .collect::<Result<Vec<_>, Error>>()
            .map(Value::Array),
        Value::Object(values) => values
            .iter()
            .map(|(key, value)| Ok((key.clone(), render_template_value(value, scope)?)))
            .collect::<Result<serde_json::Map<_, _>, Error>>()
            .map(Value::Object),
        value => Ok(value.clone()),
    }
}

fn render_template_string(value: &str, scope: &Scope) -> Result<Value, Error> {
    let trimmed = value.trim();

    if let Some(expr) = exact_template_expr(trimmed) {
        return evaluate(&parse(expr)?, scope);
    }

    let mut rendered = String::new();
    let mut rest = value;

    while let Some(start) = rest.find("{{") {
        let (before, after_start) = rest.split_at(start);
        rendered.push_str(before);

        let after_start = &after_start[2..];
        let Some(end) = after_start.find("}}") else {
            return Err(Error::new(
                ErrorCode::ExpressionParseError,
                "unterminated template expression",
            ));
        };

        let expr = after_start[..end].trim();
        let value = evaluate(&parse(expr)?, scope)?;
        rendered.push_str(&template_value_to_string(&value));
        rest = &after_start[end + 2..];
    }

    rendered.push_str(rest);
    Ok(Value::String(rendered))
}

fn exact_template_expr(value: &str) -> Option<&str> {
    value
        .strip_prefix("{{")
        .and_then(|value| value.strip_suffix("}}"))
        .map(str::trim)
}

fn template_value_to_string(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::String(value) => value.clone(),
        Value::Array(_) | Value::Object(_) => value.to_string(),
    }
}

fn build_scope(hit: &Hit, facts: &[Fact]) -> Scope {
    hit.bindings
        .iter()
        .filter_map(|(binding, fact_index)| {
            facts
                .get(*fact_index)
                .map(|fact| (binding.clone(), fact_to_value(fact)))
        })
        .collect()
}
