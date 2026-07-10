use serde_json::Value;

use crate::error::{Error, ErrorCode};
use crate::expression::{Scope, evaluate};
use crate::model::{Event, Fact, FactRef, Invocation, Matched, UpdatedFact, compiled};

use super::context::Context;
use super::hit::Hit;

pub(crate) fn execute_hits(
    rules: &[compiled::Rule],
    hits: &[Hit],
    mut ctx: Context,
) -> Result<Context, Error> {
    for hit in hits {
        ctx.push_matched(build_matched(hit, ctx.facts()));

        let Some(rule) = rules.get(hit.rule_index) else {
            continue;
        };

        for (action_index, action) in rule.actions.iter().enumerate() {
            let path = format!("rules[{}].then[{action_index}]", rule.sequence);
            execute_action(action, hit, &mut ctx)
                .map_err(|error| error.with_rule_id(hit.rule_id.clone()).with_path(path))?;
        }
    }

    Ok(ctx)
}

fn build_matched(hit: &Hit, facts: &[Fact]) -> Matched {
    Matched {
        rule_id: hit.rule_id.clone(),
        bindings: build_bindings(hit, facts),
    }
}

fn build_bindings(hit: &Hit, facts: &[Fact]) -> std::collections::BTreeMap<String, FactRef> {
    hit.bindings
        .iter()
        .filter_map(|(binding, fact_index)| {
            facts.get(*fact_index).map(|fact| {
                (
                    binding.clone(),
                    FactRef {
                        fact_type: fact.fact_type.clone(),
                        id: fact.id.clone(),
                    },
                )
            })
        })
        .collect()
}

fn execute_action(action: &compiled::Action, hit: &Hit, ctx: &mut Context) -> Result<(), Error> {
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
    let fact_index = hit.bindings.get(binding).copied().ok_or_else(|| {
        Error::new(
            ErrorCode::ActionTargetNotFound,
            format!("target binding `{binding}` was not found"),
        )
    })?;

    let scope = build_scope(hit, ctx.facts());
    let value = evaluate(value, &scope)?;
    let (fact_type, fact_id) = {
        let fact = ctx.fact_mut(fact_index).ok_or_else(|| {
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
    let scope = build_scope(hit, ctx.facts());
    let payload = match payload {
        Some(payload) => render_template(payload, &scope)?,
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
    let scope = build_scope(hit, ctx.facts());
    let args = match args {
        Some(args) => render_template(args, &scope)?,
        None => Value::Object(serde_json::Map::new()),
    };
    let bindings = build_bindings(hit, ctx.facts());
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

fn render_template(template: &compiled::Template, scope: &Scope<'_>) -> Result<Value, Error> {
    match template {
        compiled::Template::Value(value) => Ok(value.clone()),
        compiled::Template::Expression(expr) => evaluate(expr, scope),
        compiled::Template::Interpolation(parts) => {
            let mut rendered = String::new();
            for part in parts {
                match part {
                    compiled::TemplatePart::Text(text) => rendered.push_str(text),
                    compiled::TemplatePart::Expression(expr) => {
                        let value = evaluate(expr, scope)?;
                        rendered.push_str(&template_value_to_string(&value));
                    }
                }
            }
            Ok(Value::String(rendered))
        }
        compiled::Template::Array(values) => values
            .iter()
            .map(|value| render_template(value, scope))
            .collect::<Result<Vec<_>, Error>>()
            .map(Value::Array),
        compiled::Template::Object(values) => values
            .iter()
            .map(|(key, value)| Ok((key.clone(), render_template(value, scope)?)))
            .collect::<Result<serde_json::Map<_, _>, Error>>()
            .map(Value::Object),
    }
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

fn build_scope<'a>(hit: &Hit, facts: &'a [Fact]) -> Scope<'a> {
    hit.bindings
        .iter()
        .filter_map(|(binding, fact_index)| {
            facts.get(*fact_index).map(|fact| (binding.clone(), fact))
        })
        .fold(Scope::new(), |mut scope, (binding, fact)| {
            scope.insert_fact(binding, fact);
            scope
        })
}
