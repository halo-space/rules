use serde_json::{Map, Value};

use crate::Error;
use crate::error::Path;
use crate::expression::evaluate;
use crate::model::{Command, Event, compiled};

use super::bindings;
use super::context::Context;
use super::hit::Hit;
use super::output::Output;
use super::template;

mod assign;

pub(super) fn execute(
    action: &compiled::Action,
    index: usize,
    hit: &Hit<'_>,
    ctx: &mut Context<'_>,
    output: &mut Output<'_>,
) -> Result<(), Error> {
    let scope = || {
        bindings::scope(
            &hit.bindings,
            &ctx.memory,
            ctx.payloads,
            &hit.rule.vars,
            &ctx.budget,
        )
    };
    match action {
        compiled::Action::Assign { target, value } => {
            let slot = output.update()?;
            let value = evaluate(value, &scope()?)?;
            slot.commit(assign::execute(target, value, hit, &mut ctx.memory)?)
        }
        compiled::Action::Event { event, payload } => {
            let slot = output.event()?;
            let mut item = Event {
                rule_id: hit.rule.id.clone(),
                name: event.clone(),
                payload: Value::Object(Map::new()),
            };
            item.payload = template::object(
                payload.as_ref(),
                &scope()?,
                slot.preview(&item)?,
                &Path::Action(hit.rule.sequence, index, "payload"),
            )?;
            slot.commit(item)
        }
        compiled::Action::Invoke { name, args } => {
            let slot = output.command()?;
            let mut item = Command {
                name: name.clone(),
                args: Value::Object(Map::new()),
                rule_id: hit.rule.id.clone(),
                bindings: bindings::facts(hit, &ctx.memory)?,
            };
            item.args = template::object(
                args.as_ref(),
                &scope()?,
                slot.preview(&item)?,
                &Path::Action(hit.rule.sequence, index, "args"),
            )?;
            slot.commit(item)
        }
    }
}
