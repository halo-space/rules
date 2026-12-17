use std::collections::HashSet;

use super::Compiler;
use crate::error::{Error, ErrorCode, Phase};
use crate::model::{compiled, typed};

use super::{target, template, validation};

pub(super) fn compile(
    rule: &typed::Rule,
    bindings: &HashSet<String>,
    payloads: &HashSet<String>,
    vars: &HashSet<String>,
    compiler: &Compiler,
) -> Result<Vec<compiled::Action>, Error> {
    let mut names = bindings.clone();
    names.extend(payloads.iter().cloned());
    names.extend(vars.iter().cloned());
    rule.actions
        .iter()
        .enumerate()
        .map(|(index, action)| {
            let at = |error: Error, field: &str| {
                error.with_rule_id(rule.id.clone()).at(
                    Phase::Compile,
                    format!("rules[{}].then[{index}].{field}", rule.sequence),
                )
            };
            match action {
                typed::Action::Assign { target, value } => {
                    let target =
                        target::parse(target, bindings).map_err(|error| at(error, "target"))?;
                    let value = compiler.parse(value).map_err(|error| at(error, "value"))?;
                    validation::references(
                        &value,
                        &names,
                        ErrorCode::UnknownExpressionReference,
                        &rule.id,
                    )
                    .map_err(|error| at(error, "value"))?;
                    Ok(compiled::Action::Assign { target, value })
                }
                typed::Action::Event { name, payload } => {
                    let payload = payload
                        .as_ref()
                        .map(|value| template::compile(value, &names, &rule.id, compiler))
                        .transpose()
                        .map_err(|error| at(error, "payload"))?;
                    Ok(compiled::Action::Event {
                        event: name.clone(),
                        payload,
                    })
                }
                typed::Action::Invoke { name, args } => {
                    let args = args
                        .as_ref()
                        .map(|value| template::compile(value, &names, &rule.id, compiler))
                        .transpose()
                        .map_err(|error| at(error, "args"))?;
                    Ok(compiled::Action::Invoke {
                        name: name.clone(),
                        args,
                    })
                }
            }
        })
        .collect()
}
