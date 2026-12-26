use super::hit::Hit;
use super::output::Output;
use super::{Context, Hooks, action, bindings};
use crate::Error;
use crate::error::Phase;

pub(super) fn execute(
    hits: &[Hit<'_>],
    ctx: &mut Context<'_>,
    output: &mut Output<'_>,
    hooks: &mut Hooks<'_, '_>,
) -> Result<(), Error> {
    for hit in hits {
        let rule = hit.rule;
        let matched = bindings::matched(hit, &ctx.memory)?;
        output
            .selected(matched)
            .map_err(|error| error.with_rule_id(rule.id.clone()))?;

        hooks.matched(rule.sequence);
        for (action_index, action) in rule.actions.iter().enumerate() {
            action::execute(action, action_index, hit, ctx, output).map_err(|error| {
                error.with_rule_id(rule.id.clone()).at(
                    Phase::Action,
                    format!("rules[{}].then[{action_index}]", rule.sequence),
                )
            })?;
            hooks.action(&rule.id, action_index);
        }
    }

    Ok(())
}
