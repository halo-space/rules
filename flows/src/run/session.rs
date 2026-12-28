use super::buffer::Buffer;
use super::invoke::Reply;
use super::{Input, Options, View, dispatch, group};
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

/// Admit synchronously when an item is pulled. The ordered window retains
/// only the error on failure, never the rejected input.
pub(super) fn run(
    plan: &Plan,
    input: Input,
    options: Options,
    mode: Mode<'_>,
) -> impl Future<Output = Result<Output, Error>> {
    let item = mode.item();
    let width = match mode {
        Mode::Item(_) => Ok(1),
        Mode::Single | Mode::Explain(_) => options.width(&plan.limits),
    };
    let ready = width.and_then(|width| {
        let buffer = View::from(&input).admit(plan)?;
        Ok((input, buffer, width))
    });
    async move {
        let result = match ready {
            Ok((input, buffer, width)) => {
                let session = Session {
                    plan,
                    vars: &input.vars,
                    options: &options,
                    mode,
                };
                session.execute(input.message, buffer, width).await
            }
            Err(error) => Err(error),
        };
        result.inspect_err(|error| options.failed(item, error))
    }
}

impl Session<'_> {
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

    async fn execute(
        &self,
        message: Message,
        mut buffer: Buffer<'_>,
        width: usize,
    ) -> Result<Output, Error> {
        let mut first = buffer.entry(message);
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
                // Once expiry blocks dispatch, report the first failed sibling,
                // not the first successful reply still waiting to be committed.
                let first = if self.options.expired() && !self.options.is_cancelled() {
                    replies.iter().position(|r| r.result.is_err()).unwrap_or(0)
                } else {
                    0
                };
                for reply in replies.into_iter().skip(first) {
                    self.commit(reply, &mut stats, &mut buffer)?;
                }
            }
            let Some(work) = buffer.pop() else {
                break;
            };
            first = work;
        }
        buffer.finish(stats)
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
