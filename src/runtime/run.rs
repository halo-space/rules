use super::{Context, Hooks, admit, executor, r#match::r#match, output::Output, policy};
use crate::fact::Input;
use crate::limits::Run;
use crate::model::Plan;
use crate::{Decision, Error, Fact};

pub(crate) fn run<'a>(
    plan: &'a Plan,
    limits: &Run,
    input: impl Input,
    mut hooks: Hooks<'_, 'a>,
) -> Result<Decision, Error> {
    let facts = admit(input, limits)?;
    hooks.start(plan.id(), facts.len());
    let result = execute(plan, limits, facts, &mut hooks);
    hooks.finish(&result);
    result
}

fn execute<'a>(
    plan: &'a Plan,
    limits: &Run,
    facts: Vec<Fact>,
    hooks: &mut Hooks<'_, 'a>,
) -> Result<Decision, Error> {
    let mut ctx = Context::new(facts, limits, plan.payloads());
    let (hits, scan) = r#match(plan.rules(), &ctx, limits, hooks.trace())?;
    hooks.matches(&hits);
    let count = hits.len();
    let selected = policy::select(hits, plan.policy())?;
    hooks.selected(&selected);
    let mut output = Output::new(limits);
    executor::execute(&selected, &mut ctx, &mut output, hooks)?;
    output.finish(plan, ctx.memory.into_facts(), scan, count)
}
