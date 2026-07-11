use crate::error::{Error, ErrorCode};
use crate::model::compiled;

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

        for (action_index, action) in rule.actions.iter().enumerate() {
            let path = format!("rules[{}].then[{action_index}]", rule.sequence);
            action::execute(action, hit, &mut ctx)
                .map_err(|error| error.with_rule_id(hit.rule_id.clone()).with_path(path))?;
        }
    }

    Ok(ctx)
}
