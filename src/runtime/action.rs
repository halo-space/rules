use crate::Error;
use crate::error::Path;
use crate::expression::operand;
use crate::model::compiled;

use super::bindings;
use super::context::Context;
use super::hit::Hit;
use super::output::Actions;
use super::template;

mod assign;

pub(super) fn execute(
    action: &compiled::Action,
    index: usize,
    hit: &Hit<'_>,
    ctx: &mut Context<'_>,
    output: &mut Actions<'_>,
) -> Result<(), Error> {
    let scope = || {
        bindings::scope(
            &hit.bindings,
            &ctx.memory,
            ctx.payloads,
            hit.rule.vars.as_deref(),
            &ctx.budget,
        )
    };
    match action {
        compiled::Action::Assign { target, value } => {
            let slot = output.update()?;
            let (place, update) = {
                let scope = scope()?;
                let value = operand(value, &scope)?;
                let (place, change) = assign::prepare(target, value, hit, &ctx.memory)?;
                (place, slot.commit(change)?)
            };
            place.write(&mut ctx.memory, &update.value)?;
        }
        compiled::Action::Event { event, payload } => {
            let (slot, mut item) = output.event(event)?;
            if !payload.is_empty() {
                item.payload = template::object(
                    payload,
                    &scope()?,
                    slot.preview(&item)?,
                    &Path::Action(hit.rule.sequence, index, "payload"),
                )?;
            }
            slot.commit(item)?;
        }
        compiled::Action::Invoke { name, args } => {
            let (slot, mut item) = output.command(name)?;
            if !args.is_empty() {
                let remaining = slot.preview(&item)?;
                item.args = template::object(
                    args,
                    &scope()?,
                    remaining,
                    &Path::Action(hit.rule.sequence, index, "args"),
                )?;
            }
            slot.commit(item)?;
        }
    }
    Ok(())
}
