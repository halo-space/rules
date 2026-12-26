use super::Options;
use super::buffer::Buffer;
use super::invoke::Reply;
use super::{dispatch, group};
use crate::explain::Trace;
use crate::limits::checked_add;
use crate::observer::Call;
use crate::{Error, Message, Output, Plan, Stats, Vars};

pub(super) enum Mode<'a> {
    Single,
    Item(usize),
    Explain(&'a Trace),
}

impl Mode<'_> {
    fn item(&self) -> Option<usize> {
        match self {
            Self::Item(index) => Some(*index),
            Self::Single | Self::Explain(_) => None,
        }
    }
}

pub(super) struct Session<'a> {
    pub(super) plan: &'a Plan,
    pub(super) vars: &'a Vars,
    pub(super) options: &'a Options,
    pub(super) mode: Mode<'a>,
}

impl<'a> Session<'a> {
    pub(super) fn new(
        plan: &'a Plan,
        vars: &'a Vars,
        options: &'a Options,
        mode: Mode<'a>,
    ) -> Self {
        Self {
            plan,
            vars,
            options,
            mode,
        }
    }

    pub(super) fn observation(
        &self,
        source: usize,
        step: usize,
    ) -> Option<(&dyn crate::Observer, Call<'_>)> {
        let observer = self.options.observer.as_deref()?;
        let call = Call {
            item: self.mode.item(),
            node: &self.plan.nodes[source].id,
            step,
        };
        Some((observer, call))
    }

    pub(super) async fn run(&self, message: Message) -> Result<Output, Error> {
        self.execute(message)
            .await
            .inspect_err(|error| self.options.failed(self.mode.item(), error))
    }

    async fn execute(&self, message: Message) -> Result<Output, Error> {
        let width = if matches!(self.mode, Mode::Item(_)) {
            1
        } else {
            self.options.width(&self.plan.limits)?
        };
        let (mut buffer, mut first) = Buffer::start(self.plan, message)?;
        let mut stats = Stats::default();
        let max = self.plan.limits.max_steps;
        loop {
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
            let Some(work) = buffer.pop() else {
                break;
            };
            first = work;
        }
        let completions = buffer.finish()?;
        stats.completions = completions.len();
        Ok(Output::new(self.plan.id.clone(), stats, completions))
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
        let observation = self.observation(source, step);
        let emits = dispatch::apply(source, step, node, outcome, buffer, |route, targets| {
            if let Some((observer, call)) = observation {
                observer.on_route(call, route, targets);
            }
        })
        .map_err(|error| {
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
