use crate::Error;
use crate::error::{Path, Phase};
use crate::model::{compiled, typed};

use super::Compiler;
use super::names::Names;
use super::{target, template};

pub(super) fn compile(
    rule: &typed::Rule,
    names: &Names<'_>,
    compiler: &Compiler,
) -> Result<Vec<compiled::Action>, Error> {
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
            let object = |fields, field| {
                template::object(
                    fields,
                    names,
                    &rule.id,
                    compiler,
                    &Path::Action(rule.sequence, index, field),
                )
            };
            match action {
                typed::Action::Assign { target, value } => {
                    let target = target::parse(
                        target,
                        |root| names.bindings.contains(root),
                        &compiler.limits.compile,
                    )
                    .map_err(|error| at(error, "target"))?;
                    let value = compiler.parse(value).map_err(|error| at(error, "value"))?;
                    names
                        .check(&value, &rule.id)
                        .map_err(|error| at(error, "value"))?;
                    Ok(compiled::Action::Assign { target, value })
                }
                typed::Action::Event { name, payload } => Ok(compiled::Action::Event {
                    event: name.clone(),
                    payload: object(payload, "payload")?,
                }),
                typed::Action::Invoke { name, args } => Ok(compiled::Action::Invoke {
                    name: name.clone(),
                    args: object(args, "args")?,
                }),
            }
        })
        .collect()
}
