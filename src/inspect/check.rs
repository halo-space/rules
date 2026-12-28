//! Validate the same parsed expressions used for dependency inspection.
//! The flattened dependency lists omit type information and template locations.
use std::collections::HashMap;
use std::sync::Arc;

use serde_json::Value;

use super::Fields;
use crate::Error;
use crate::error::{Code, Phase};
use crate::model::compiled::{Predicate, Rule};

mod action;
mod assign;
mod expr;
mod path;
mod shape;

use shape::{Hint, Kind, Shape};

struct Scope<'a> {
    names: HashMap<&'a str, Hint<'a>>,
    payloads: &'a HashMap<String, Value>,
    lists: Vec<Vec<Hint<'a>>>,
}

pub(crate) fn rule(
    rule: &Rule,
    fields: &HashMap<String, Arc<Fields>>,
    payloads: &HashMap<String, Value>,
) -> Result<(), Error> {
    let mut scope = Scope {
        names: HashMap::new(),
        lists: Vec::new(),
        payloads,
    };
    for pattern in &rule.when {
        if let Some(data) = fields.get(&pattern.fact_type) {
            scope
                .names
                .insert(&pattern.binding, Hint::new(Shape::Fact(data)));
        }
    }
    if scope.names.is_empty() {
        return Ok(());
    }

    // Scope and binding visibility were already validated by the compiler.
    if let Some(vars) = &rule.vars {
        for var in vars.declarations() {
            let hint = scope
                .capture(&var.value)
                .map_err(|error| error.at(Phase::Compile, &var.path))?;
            scope.names.insert(&var.name, hint);
        }
    }
    for (index, pattern) in rule.when.iter().enumerate() {
        if let Some(condition) = &pattern.condition {
            for predicate in &condition.predicates {
                let (Predicate::Alpha(expr) | Predicate::Join(expr)) = predicate;
                scope.expect(expr, Kind::Bool).map_err(|error| {
                    error.at(
                        Phase::Compile,
                        format!("rules[{}].when[{index}].where", rule.sequence),
                    )
                })?;
            }
        }
    }
    for (index, action) in rule.actions.iter().enumerate() {
        scope.action(action, rule.sequence, index)?;
    }
    Ok(())
}

fn conflict(message: impl Into<String>) -> Error {
    Error::new(Code::InvalidSchema, message)
}
