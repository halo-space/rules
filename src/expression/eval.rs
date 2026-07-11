use std::collections::HashMap;

use serde_json::Value;

use super::ast::{BinaryOp, Builtin, Expr, Path, UnaryOp};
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

    pub(crate) fn insert_fact(&mut self, binding: String, fact: &'a Fact) {
        self.sources.insert(binding, Source::Fact(fact));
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
        Some(Source::Value(value)) => resolve_value_path(value, &path.fields),
        Some(Source::Fact(fact)) => resolve_fact_path(fact, &path.fields),
        None => Ok(Value::Null),
    }
}

fn resolve_fact_path(fact: &Fact, fields: &[String]) -> Result<Value, Error> {
    let Some((field, remaining)) = fields.split_first() else {
        return Ok(project_fact(fact));
    };

    match field.as_str() {
        "id" => resolve_value_path(&Value::String(fact.id.clone()), remaining),
        "type" => resolve_value_path(&Value::String(fact.fact_type.clone()), remaining),
        "data" => resolve_value_path(&fact.data, remaining),
        field => {
            let value = fact.data.as_object().and_then(|data| data.get(field));
            resolve_optional_path(value, remaining)
        }
    }
}

fn resolve_value_path(value: &Value, fields: &[String]) -> Result<Value, Error> {
    resolve_optional_path(Some(value), fields)
}

fn resolve_optional_path(mut current: Option<&Value>, fields: &[String]) -> Result<Value, Error> {
    for field in fields {
        current = match current {
            Some(Value::Object(object)) => object.get(field),
            Some(Value::Null) | None => return Ok(Value::Null),
            Some(other) => {
                return Err(eval_error(format!(
                    "cannot access field `{field}` on {}",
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
    let args = args
        .iter()
        .map(|arg| evaluate(arg, scope))
        .collect::<Result<Vec<_>, Error>>()?;
    builtins::call(function, &args)
}
