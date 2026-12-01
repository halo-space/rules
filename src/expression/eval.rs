use std::collections::HashMap;

use serde_json::Value;

use super::ast::{BinaryOp, Builtin, Expr, Path, Segment, UnaryOp};
use super::builtins;
use super::equality::evaluate_comparison;
use super::number::{evaluate_arithmetic, negate_number};
use super::value::{as_bool, eval_error, type_name};
use crate::error::Error;
use crate::model::Fact;

#[derive(Debug, Default)]
pub(crate) struct Scope<'a> {
    sources: HashMap<String, Source<'a>>,
}

#[derive(Debug)]
enum Source<'a> {
    Value(Value),
    ValueRef(&'a Value),
    Fact(&'a Fact),
}

impl<'a> Scope<'a> {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    #[allow(dead_code)]
    pub(crate) fn insert(&mut self, binding: String, value: Value) {
        self.sources.insert(binding, Source::Value(value));
    }

    pub(crate) fn insert_ref(&mut self, binding: String, value: &'a Value) {
        self.sources.insert(binding, Source::ValueRef(value));
    }

    pub(crate) fn insert_fact(&mut self, binding: String, fact: &'a Fact) {
        self.sources.insert(binding, Source::Fact(fact));
    }

    pub(crate) fn remove(&mut self, binding: &str) {
        self.sources.remove(binding);
    }
}

pub(crate) fn evaluate(expr: &Expr, scope: &Scope<'_>) -> Result<Value, Error> {
    match expr {
        Expr::Literal(value) => Ok(value.clone()),
        Expr::Array(items) => items
            .iter()
            .map(|item| evaluate(item, scope))
            .collect::<Result<Vec<_>, Error>>()
            .map(Value::Array),
        Expr::Path(path) => evaluate_path(path, scope),
        Expr::Call { function, args } => evaluate_call(*function, args, scope),
        Expr::Unary { op, expr } => evaluate_unary(*op, expr, scope),
        Expr::Binary { left, op, right } => evaluate_binary(left, *op, right, scope),
    }
}

fn evaluate_path(path: &Path, scope: &Scope<'_>) -> Result<Value, Error> {
    match scope.sources.get(&path.root) {
        Some(Source::Value(value)) => resolve_value_path(value, &path.fields, &path.optional),
        Some(Source::ValueRef(value)) => resolve_value_path(value, &path.fields, &path.optional),
        Some(Source::Fact(fact)) => resolve_fact_path(fact, &path.fields, &path.optional),
        None => Ok(Value::Null),
    }
}

fn resolve_fact_path(fact: &Fact, fields: &[Segment], optional: &[bool]) -> Result<Value, Error> {
    let Some((segment, remaining)) = fields.split_first() else {
        return Ok(project_fact(fact));
    };

    match segment {
        Segment::Field(field) if field == "id" => {
            resolve_value_path(&Value::String(fact.id.clone()), remaining, &optional[1..])
        }
        Segment::Field(field) if field == "type" => resolve_value_path(
            &Value::String(fact.fact_type.clone()),
            remaining,
            &optional[1..],
        ),
        Segment::Field(field) if field == "data" => {
            resolve_value_path(&fact.data, remaining, &optional[1..])
        }
        Segment::Field(field) => {
            let value = fact.data.as_object().and_then(|data| data.get(field));
            resolve_optional_path(value, remaining, &optional[1..])
        }
        Segment::Index(_) | Segment::Key(_) => {
            resolve_optional_path(None, remaining, &optional[1..])
        }
    }
}

fn resolve_value_path(
    value: &Value,
    fields: &[Segment],
    optional: &[bool],
) -> Result<Value, Error> {
    resolve_optional_path(Some(value), fields, optional)
}

fn resolve_optional_path(
    mut current: Option<&Value>,
    fields: &[Segment],
    optional: &[bool],
) -> Result<Value, Error> {
    for (position, segment) in fields.iter().enumerate() {
        let safe = optional.get(position).copied().unwrap_or(false);
        current = match current {
            Some(Value::Object(object)) => match segment {
                Segment::Field(field) | Segment::Key(field) => object.get(field),
                Segment::Index(_) => {
                    if safe {
                        return Ok(Value::Null);
                    }
                    return Err(eval_error("array index cannot be used on an object"));
                }
            },
            Some(Value::Array(values)) => match segment {
                Segment::Index(index) => values.get(*index),
                Segment::Field(field) | Segment::Key(field) => {
                    if safe {
                        return Ok(Value::Null);
                    }
                    return Err(eval_error(format!("cannot access key `{field}` on array")));
                }
            },
            Some(Value::Null) | None => return Ok(Value::Null),
            Some(other) => {
                if safe {
                    return Ok(Value::Null);
                }
                return Err(eval_error(format!(
                    "cannot access path segment on {}",
                    type_name(other)
                )));
            }
        };
    }

    Ok(current.cloned().unwrap_or(Value::Null))
}

fn project_fact(fact: &Fact) -> Value {
    let mut object = fact.data.as_object().cloned().unwrap_or_default();
    object.insert("id".to_owned(), Value::String(fact.id.clone()));
    object.insert("type".to_owned(), Value::String(fact.fact_type.clone()));
    object.insert("data".to_owned(), fact.data.clone());
    Value::Object(object)
}

fn evaluate_unary(op: UnaryOp, expr: &Expr, scope: &Scope<'_>) -> Result<Value, Error> {
    let value = evaluate(expr, scope)?;
    match op {
        UnaryOp::Not => Ok(Value::Bool(!as_bool(&value)?)),
        UnaryOp::Neg => negate_number(&value),
    }
}

fn evaluate_binary(
    left: &Expr,
    op: BinaryOp,
    right: &Expr,
    scope: &Scope<'_>,
) -> Result<Value, Error> {
    match op {
        BinaryOp::And => {
            let left = evaluate(left, scope)?;
            if !as_bool(&left)? {
                return Ok(Value::Bool(false));
            }

            let right = evaluate(right, scope)?;
            Ok(Value::Bool(as_bool(&right)?))
        }
        BinaryOp::Or => {
            let left = evaluate(left, scope)?;
            if as_bool(&left)? {
                return Ok(Value::Bool(true));
            }

            let right = evaluate(right, scope)?;
            Ok(Value::Bool(as_bool(&right)?))
        }
        BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => {
            let left = evaluate(left, scope)?;
            let right = evaluate(right, scope)?;
            evaluate_arithmetic(&left, op, &right)
        }
        _ => {
            let left = evaluate(left, scope)?;
            let right = evaluate(right, scope)?;
            evaluate_comparison(&left, op, &right)
        }
    }
}

fn evaluate_call(function: Builtin, args: &[Expr], scope: &Scope<'_>) -> Result<Value, Error> {
    if matches!(
        function,
        Builtin::Exists | Builtin::IsMissing | Builtin::IsNull
    ) {
        if args.len() != 1 {
            return Err(eval_error(format!(
                "function `{}` expects 1 arguments, got {}",
                function.name(),
                args.len()
            )));
        }
        let Expr::Path(path) = &args[0] else {
            return Err(eval_error(format!(
                "function `{}` requires a path argument",
                function.name()
            )));
        };
        let presence = resolve_path_presence(path, scope);
        return Ok(Value::Bool(match function {
            Builtin::Exists => !matches!(presence, PathPresence::Missing),
            Builtin::IsMissing => matches!(presence, PathPresence::Missing),
            Builtin::IsNull => matches!(presence, PathPresence::Null),
            _ => unreachable!("presence builtin was checked above"),
        }));
    }
    let args = args
        .iter()
        .map(|arg| evaluate(arg, scope))
        .collect::<Result<Vec<_>, Error>>()?;
    builtins::call(function, &args)
}

#[derive(Clone, Copy)]
enum PathPresence {
    Missing,
    Null,
    Present,
}

fn resolve_path_presence(path: &Path, scope: &Scope<'_>) -> PathPresence {
    match scope.sources.get(&path.root) {
        Some(Source::Value(value)) => resolve_value_presence(value, &path.fields),
        Some(Source::ValueRef(value)) => resolve_value_presence(value, &path.fields),
        Some(Source::Fact(fact)) => resolve_fact_presence(fact, &path.fields),
        None => PathPresence::Missing,
    }
}

fn resolve_fact_presence(fact: &Fact, fields: &[Segment]) -> PathPresence {
    let Some((segment, remaining)) = fields.split_first() else {
        return PathPresence::Present;
    };

    match segment {
        Segment::Field(field) if (field == "id" || field == "type") && remaining.is_empty() => {
            PathPresence::Present
        }
        Segment::Field(field) if field == "id" || field == "type" => PathPresence::Missing,
        Segment::Field(field) if field == "data" => resolve_value_presence(&fact.data, remaining),
        Segment::Field(field) => fact
            .data
            .as_object()
            .and_then(|data| data.get(field))
            .map_or(PathPresence::Missing, |value| {
                resolve_value_presence(value, remaining)
            }),
        Segment::Index(_) | Segment::Key(_) => PathPresence::Missing,
    }
}

fn resolve_value_presence(value: &Value, fields: &[Segment]) -> PathPresence {
    if fields.is_empty() {
        return if value.is_null() {
            PathPresence::Null
        } else {
            PathPresence::Present
        };
    }
    let mut current = Some(value);
    for segment in fields {
        current = match current {
            Some(Value::Object(object)) => match segment {
                Segment::Field(field) | Segment::Key(field) => object.get(field),
                Segment::Index(_) => None,
            },
            Some(Value::Array(values)) => match segment {
                Segment::Index(index) => values.get(*index),
                Segment::Field(_) | Segment::Key(_) => None,
            },
            Some(Value::Null | _) | None => return PathPresence::Missing,
        };
    }
    match current {
        Some(value) if value.is_null() => PathPresence::Null,
        Some(_) => PathPresence::Present,
        None => PathPresence::Missing,
    }
}
