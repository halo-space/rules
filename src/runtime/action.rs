use crate::error::Error;
use crate::expression::evaluate;
use crate::model::{Event, Invocation, compiled};

use super::bindings;
use super::context::Context;
use super::hit::Hit;
use super::template;

mod assign;

pub(super) fn execute(
    action: &compiled::Action,
    hit: &Hit,
    ctx: &mut Context,
    vars: &[compiled::Var],
) -> Result<(), Error> {
    let scope = bindings::scope(
        &hit.bindings,
        ctx.memory(),
        ctx.payloads(),
        vars,
        &ctx.calls,
    )?;
    match action {
        compiled::Action::Assign { target, value } => {
            let value = evaluate(value, &scope)?;
            assign::execute(target, value, hit, ctx)
        }
        compiled::Action::Event { event, payload } => {
            let payload = template::object(payload.as_ref(), &scope)?;
            ctx.push_event(Event {
                name: event.clone(),
                payload,
            })
        }
        compiled::Action::Invoke { name, args } => {
            let args = template::object(args.as_ref(), &scope)?;
            ctx.push_invocation(Invocation {
                name: name.clone(),
                args,
                rule_id: hit.rule_id.clone(),
                bindings: bindings::facts(hit, ctx.memory())?,
            })
        }
    }
}
