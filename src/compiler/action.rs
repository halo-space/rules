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
            match action {
                typed::Action::Assign { target, value } => {
                    let target = target::parse(target, names.bindings, &compiler.limits.compile)
                        .map_err(|error| at(error, "target"))?;
                    let value = compiler.parse(value).map_err(|error| at(error, "value"))?;
                    names
                        .check(&value, &rule.id)
                        .map_err(|error| at(error, "value"))?;
                    Ok(compiled::Action::Assign { target, value })
                }
                typed::Action::Event { name, payload } => {
                    let payload = payload
                        .as_ref()
                        .map(|value| {
                            template::compile(
                                value,
                                names,
                                &rule.id,
                                compiler,
                                &Path::Action(rule.sequence, index, "payload"),
                            )
                        })
                        .transpose()?;
                    Ok(compiled::Action::Event {
                        event: name.clone(),
                        payload,
                    })
                }
                typed::Action::Invoke { name, args } => {
                    let args = args
                        .as_ref()
                        .map(|value| {
                            template::compile(
                                value,
                                names,
                                &rule.id,
                                compiler,
                                &Path::Action(rule.sequence, index, "args"),
                            )
                        })
                        .transpose()?;
                    Ok(compiled::Action::Invoke {
                        name: name.clone(),
                        args,
                    })
                }
            }
        })
        .collect()
}
