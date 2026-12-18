use super::output::Output;
use super::{Context, Hooks, apply_policy, executor, r#match, validate_input};
use crate::model::Plan;
use crate::{Decision, Error, Fact, Limits};

pub(crate) fn run<'a>(
    plan: &'a Plan,
    limits: &Limits,
    facts: Vec<Fact>,
    mut hooks: Hooks<'_, 'a>,
) -> Result<Decision, Error> {
    validate_input(&facts, limits)?;
    hooks.start(plan.id(), facts.len());
    let result = execute(plan, limits, facts, &mut hooks);
    hooks.finish(&result);
    result
}

fn execute<'a>(
    plan: &'a Plan,
    limits: &Limits,
    facts: Vec<Fact>,
    hooks: &mut Hooks<'_, 'a>,
) -> Result<Decision, Error> {
    let mut ctx = Context::new(facts, limits, plan.payloads());
    let (hits, scan) = r#match(plan.rules(), &ctx, limits, hooks.trace())?;
    let count = hits.len();
    let selected = apply_policy(hits, plan.policy())?;
    hooks.selected(&selected);
    let mut output = Output::new(limits);
    executor::execute(plan.rules(), &selected, &mut ctx, &mut output, hooks)?;
    output.finish(plan, ctx.memory.into_facts(), scan, count)
}
