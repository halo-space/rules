use std::collections::{HashMap, HashSet};

use super::Compiler;
use crate::error::{Error, ErrorCode, Phase};
use crate::expression;
use crate::model::{Mode, compiled, typed};

use super::validation;

pub(super) fn compile(
    rule: &typed::Rule,
    payloads: &HashSet<String>,
    compiler: &Compiler,
) -> Result<Vec<compiled::Var>, Error> {
    if rule.vars.is_empty() {
        return Ok(Vec::new());
    }
    let mut available = payloads.clone();
    available.extend(rule.when.iter().map(|pattern| pattern.binding.clone()));
    let mut vars = Vec::with_capacity(rule.vars.len());
    for (index, var) in rule.vars.iter().enumerate() {
        let path = format!("rules[{}].vars[{index}].expression", rule.sequence);
        if !expression::is_identifier(&var.name) || available.contains(&var.name) {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("invalid or conflicting var name `{}`", var.name),
            )
            .at(
                Phase::Compile,
                format!("rules[{}].vars[{index}].name", rule.sequence),
            ));
        }
        if var.expression.trim().is_empty() {
            return Err(Error::new(
                ErrorCode::InvalidSchema,
                format!("var `{}` has an empty expression", var.name),
            )
            .at(Phase::Compile, path));
        }
        let value = compiler
            .parse(&var.expression)
            .map_err(|error| error.at(Phase::Compile, &path))?;
        validation::references(
            &value,
            &available,
            ErrorCode::UnknownExpressionReference,
            &rule.id,
        )
        .map_err(|error| error.at(Phase::Compile, &path))?;
        available.insert(var.name.clone());
        vars.push(compiled::Var {
            path,
            name: var.name.clone(),
            value,
        });
    }
    Ok(vars)
}

// Declarations can refer only to earlier vars. A quantified candidate is
// visible inside its own condition and never escapes into the next scope.
pub(super) fn visible(
    vars: &[compiled::Var],
    patterns: &[compiled::Pattern],
    payloads: &HashSet<String>,
) -> Result<HashSet<String>, Error> {
    let mut exposed = HashSet::new();
    if vars.is_empty() {
        return Ok(exposed);
    }
    let dependencies = vars
        .iter()
        .map(|var| (var.name.as_str(), (var, expression::references(&var.value))))
        .collect::<HashMap<_, _>>();
    let mut visible = payloads.clone();
    for pattern in patterns {
        visible.insert(pattern.binding.clone());
        if let Some(condition) = &pattern.condition {
            check(condition, &dependencies, &visible)?;
        }
        if pattern.mode != Mode::One {
            visible.remove(&pattern.binding);
        }
    }
    for var in vars {
        let (_, refs) = &dependencies[var.name.as_str()];
        if refs.iter().all(|name| visible.contains(name)) {
            visible.insert(var.name.clone());
            exposed.insert(var.name.clone());
        }
    }
    Ok(exposed)
}

fn check(
    condition: &compiled::Condition,
    dependencies: &HashMap<&str, (&compiled::Var, Vec<String>)>,
    visible: &HashSet<String>,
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
        let Some((var, refs)) = dependencies.get(name.as_str()) else {
            continue;
        };
        if !checked.insert(var.name.as_str()) {
            continue;
        }
        for reference in refs {
            if dependencies.contains_key(reference.as_str()) {
                pending.push(reference.clone());
            } else if !visible.contains(reference) {
                return Err(Error::new(
                    ErrorCode::UnknownPatternReference,
                    format!("var `{name}` references binding `{reference}` before it is visible"),
                )
                .at(Phase::Compile, &var.path));
            }
        }
    }
    Ok(())
}
