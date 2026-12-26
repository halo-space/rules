use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::Error;
use crate::error::{Code, Phase};
use crate::expression;
use crate::model::{Mode, compiled, typed};

use super::Compiler;
use super::names::Names;

pub(super) fn compile(
    rule: &typed::Rule,
    payloads: &HashMap<String, Value>,
    compiler: &Compiler,
) -> Result<Vec<compiled::Var>, Error> {
    if rule.vars.is_empty() {
        return Ok(Vec::new());
    }
    let bindings = rule.when.iter().map(|p| p.binding.as_str()).collect();
    let mut previous = HashSet::new();
    let mut vars = Vec::with_capacity(rule.vars.len());
    for (index, var) in rule.vars.iter().enumerate() {
        let path = format!("rules[{}].vars[{index}].expression", rule.sequence);
        let names = Names {
            payloads,
            bindings: &bindings,
            vars: &previous,
        };
        if !expression::is_identifier(&var.name) || names.contains(&var.name) {
            return Err(Error::new(
                Code::InvalidSchema,
                format!("invalid or conflicting var name `{}`", var.name),
            )
            .at(
                Phase::Compile,
                format!("rules[{}].vars[{index}].name", rule.sequence),
            ));
        }
        if var.expression.trim().is_empty() {
            return Err(Error::new(
                Code::InvalidSchema,
                format!("var `{}` has an empty expression", var.name),
            )
            .at(Phase::Compile, path));
        }
        let value = compiler
            .parse(&var.expression)
            .map_err(|error| error.at(Phase::Compile, &path))?;
        names
            .check(&value, &rule.id)
            .map_err(|error| error.at(Phase::Compile, &path))?;
        previous.insert(var.name.as_str());
        vars.push(compiled::Var {
            path,
            name: var.name.as_str().into(),
            value,
        });
    }
    Ok(vars)
}

// Declarations can refer only to earlier vars. A quantified candidate is
// visible inside its own condition and never escapes into the next scope.
pub(super) fn visible<'a>(
    vars: &'a [compiled::Var],
    patterns: &[compiled::Pattern],
    payloads: &HashMap<String, Value>,
) -> Result<HashSet<&'a str>, Error> {
    let mut exposed = HashSet::new();
    if vars.is_empty() {
        return Ok(exposed);
    }
    let dependencies = vars
        .iter()
        .map(|var| (var.name.as_ref(), (var, expression::references(&var.value))))
        .collect::<HashMap<_, _>>();
    let mut bindings = HashSet::new();
    for pattern in patterns {
        bindings.insert(pattern.binding.as_str());
        if let Some(condition) = &pattern.condition {
            check(
                condition,
                &dependencies,
                &Names {
                    payloads,
                    bindings: &bindings,
                    vars: &exposed,
                },
            )?;
        }
        if pattern.mode != Mode::One {
            bindings.remove(pattern.binding.as_str());
        }
    }
    for var in vars {
        let (_, refs) = &dependencies[var.name.as_ref()];
        let names = Names {
            payloads,
            bindings: &bindings,
            vars: &exposed,
        };
        if refs.iter().all(|name| names.contains(name)) {
            exposed.insert(var.name.as_ref());
        }
    }
    Ok(exposed)
}

fn check(
    condition: &compiled::Condition,
    dependencies: &HashMap<&str, (&compiled::Var, Vec<&str>)>,
    visible: &Names<'_>,
) -> Result<(), Error> {
    let mut checked = HashSet::new();
    let mut pending = Vec::new();
    for predicate in &condition.predicates {
        if let compiled::Predicate::Join(expr) = predicate {
            pending.extend(expression::references(expr));
        }
    }
    pending.reverse();
    while let Some(name) = pending.pop() {
        let Some((var, refs)) = dependencies.get(name) else {
            continue;
        };
        if !checked.insert(var.name.as_ref()) {
            continue;
        }
        for &reference in refs {
            if dependencies.contains_key(reference) {
                pending.push(reference);
            } else if !visible.contains(reference) {
                return Err(Error::new(
                    Code::UnknownPatternReference,
                    format!("var `{name}` references binding `{reference}` before it is visible"),
                )
                .at(Phase::Compile, &var.path));
            }
        }
    }
    Ok(())
}
