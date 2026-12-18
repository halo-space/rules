use super::hit::Hit;
use super::output::Output;
use super::{Context, Hooks, action, bindings};
use crate::error::{Code, Error, Phase};
use crate::model::compiled;

#[cfg(test)]
mod tests;

pub(super) fn execute(
    rules: &[compiled::Rule],
    hits: &[Hit],
    ctx: &mut Context<'_>,
    output: &mut Output<'_>,
    hooks: &mut Hooks<'_, '_>,
) -> Result<(), Error> {
    for hit in hits {
        let rule = rules.get(hit.rule_index).ok_or_else(|| {
            Error::new(
                Code::InvalidFact,
                format!("Hit references unknown rule index {}", hit.rule_index),
            )
            .with_rule_id(hit.rule_id.clone())
        })?;
        let matched = bindings::matched(hit, &ctx.memory)?;
        output
            .selected(matched)
            .map_err(|error| error.with_rule_id(hit.rule_id.clone()))?;

        for (action_index, action) in rule.actions.iter().enumerate() {
            action::execute(action, action_index, hit, ctx, &rule.vars, output).map_err(
                |error| {
                    error.with_rule_id(hit.rule_id.clone()).at(
                        Phase::Action,
                        format!("rules[{}].then[{action_index}]", rule.sequence),
                    )
                },
            )?;
            output.action()?;
            hooks.action(&hit.rule_id, action_index);
        }
    }

    Ok(())
}
