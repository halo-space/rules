use crate::error::{Error, ErrorCode, ErrorPhase};
use crate::model::compiled;
use crate::observer::Observer;

use super::action;
use super::bindings;
use super::context::Context;
use super::hit::Hit;

#[cfg(test)]
mod tests;

pub(crate) fn execute_hits(
    rules: &[compiled::Rule],
    hits: &[Hit],
    mut ctx: Context,
    mut observer: Option<&mut dyn Observer>,
) -> Result<Context, Error> {
    for hit in hits {
        let rule = rules.get(hit.rule_index).ok_or_else(|| {
            Error::new(
                ErrorCode::InvalidFact,
                format!("Hit references unknown rule index {}", hit.rule_index),
            )
            .with_rule_id(hit.rule_id.clone())
        })?;
        let matched = bindings::matched(hit, ctx.memory())?;
        ctx.push_matched(matched);
        ctx.stats_mut().selected_hits += 1;

        for (action_index, action) in rule.actions.iter().enumerate() {
            let path = format!("rules[{}].then[{action_index}]", rule.sequence);
            action::execute(action, hit, &mut ctx, &rule.vars).map_err(|error| {
                error
                    .with_rule_id(hit.rule_id.clone())
                    .with_path(path.clone())
                    .with_location(ErrorPhase::Action, path)
            })?;
            ctx.stats_mut().actions_executed += 1;
            if let Some(observer) = observer.as_deref_mut() {
                observer.on_action(&hit.rule_id, action_index);
            }
        }
    }

    Ok(ctx)
}
