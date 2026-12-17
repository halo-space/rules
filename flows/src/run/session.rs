use super::Options;
use super::buffer::{Buffer, Work};
use super::{dispatch, group};
use crate::flow::Context as Invocation;
use crate::limits::checked_add;
use crate::{Context, Error, Message, Outcome, Output, Plan, Stats};

pub(super) struct Session<'a> {
    pub plan: &'a Plan,
    context: &'a Context,
    options: &'a Options,
}

pub(super) struct Reply {
    pub source: usize,
    pub step: usize,
    pub bytes: usize,
    pub result: Result<Outcome, Error>,
}

impl<'a> Session<'a> {
    pub(super) fn new(plan: &'a Plan, context: &'a Context, options: &'a Options) -> Self {
        Self {
            plan,
            context,
            options,
        }
    }

    pub(super) async fn run(&self, message: Message, width: usize) -> Result<Output, Error> {
        let entry = &self.plan.nodes[self.plan.entry];
        let mut buffer = Buffer::new(self.plan, message)
            .map_err(|error| error.with_context(&entry.id, Some(1)))?;
        let mut stats = Stats::default();
        let max = self.plan.limits.max_steps;
        while let Some(first) = buffer.pop() {
            let next = stats.steps.saturating_add(1);
            let node = &self.plan.nodes[first.node];
            self.options.check(&node.id, next)?;
            checked_add("executed steps", stats.steps, 1, max)
                .map_err(|error| error.with_context(&node.id, Some(next)))?;
            let count = width.min(1 + buffer.ready()).min(max - stats.steps);
            if count == 1 {
                let reply = self.invoke(first, next).await;
                self.commit(reply, &mut stats, &mut buffer)?;
            } else {
                let replies = group::run(self, &mut buffer, first, next, count).await?;
                for reply in replies {
                    self.commit(reply, &mut stats, &mut buffer)?;
                }
            }
        }
        let completions = buffer.finish()?;
        stats.completions = completions.len();
        Ok(Output::new(self.plan.id.clone(), stats, completions))
    }

    pub(super) async fn invoke(&self, work: Work, step: usize) -> Reply {
        let source = work.node;
        let node = &self.plan.nodes[source];
        let context = Invocation::new(self.context, self.options, &node.id, step);
        let result = match context.check() {
            Ok(()) => node.component.execute(&context, work.message).await,
            Err(error) => Err(error),
        };
        Reply {
            source,
            step,
            bytes: work.bytes,
            result,
        }
    }

    fn commit(
        &self,
        reply: Reply,
        stats: &mut Stats,
        buffer: &mut Buffer<'_>,
    ) -> Result<(), Error> {
        let Reply {
            source,
            step,
            bytes,
            result,
        } = reply;
        let node = &self.plan.nodes[source];
        let outcome = result.map_err(|error| error.with_context(&node.id, Some(step)))?;
        self.options.check(&node.id, step)?;
        buffer.release(bytes);
        let emits = dispatch::apply(source, node, outcome, buffer).map_err(|error| {
            if error.node().is_some() {
                error
            } else {
                error.with_context(&node.id, Some(step))
            }
        })?;
        stats.steps = step;
        stats.emits = checked_add("emissions", stats.emits, emits, usize::MAX)
            .map_err(|error| error.with_context(&node.id, Some(step)))?;
        Ok(())
    }
}
