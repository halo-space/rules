use std::collections::VecDeque;

use super::joins::Joins;
use crate::error::limit;
use crate::limits::checked_add;
use crate::{Completion, Error, Message, Output, Plan, Route, Stats, output};

pub(super) struct Work {
    pub node: usize,
    pub message: Message,
    pub bytes: usize,
}

/// Tracks queued inputs, admitted work, waiting joins and completed messages.
pub(super) struct Buffer<'a> {
    plan: &'a Plan,
    pending: VecDeque<Work>,
    joins: Joins,
    completed: Vec<Completion>,
    output: output::Budget,
    count: usize,
    bytes: usize,
}

impl<'a> Buffer<'a> {
    // Reserve the entry without cloning the message or allocating a queue.
    pub(super) fn new(plan: &'a Plan, input: &Message) -> Result<Self, Error> {
        let mut buffer = Self {
            plan,
            pending: VecDeque::new(),
            joins: Joins::default(),
            completed: Vec::new(),
            output: output::Budget::new(plan.limits.max_output_bytes),
            count: 0,
            bytes: 0,
        };
        buffer.reserve(input, 1)?;
        Ok(buffer)
    }

    pub(super) fn entry(&self, message: Message) -> Work {
        Work {
            node: self.plan.entry,
            message,
            bytes: self.bytes,
        }
    }

    pub(super) fn ready(&self) -> usize {
        self.pending.len()
    }

    pub(super) fn pop(&mut self) -> Option<Work> {
        self.pending.pop_front()
    }

    /// Keep later inputs charged until their turn in FIFO commit order.
    pub(super) fn release(&mut self, bytes: usize) {
        self.count -= 1;
        self.bytes -= bytes;
    }

    pub(super) fn enqueue(
        &mut self,
        source: usize,
        step: usize,
        others: &[usize],
        last: usize,
        message: Message,
    ) -> Result<(), Error> {
        let bytes = self.reserve(&message, others.len() + 1)?;
        for &target in others {
            self.send(source, step, target, message.clone(), bytes)?;
        }
        self.send(source, step, last, message, bytes)
    }

    fn send(
        &mut self,
        source: usize,
        step: usize,
        node: usize,
        message: Message,
        bytes: usize,
    ) -> Result<(), Error> {
        let (message, bytes) = if let Some(slots) = self.plan.joins.get(&node) {
            let at = |error: Error| {
                error
                    .at_node(&self.plan.nodes[node].id)
                    .input(&self.plan.nodes[source].id, step)
            };
            let Some((message, held)) = self
                .joins
                .push(node, slots[&source], slots.len(), message, bytes)
                .map_err(at)?
            else {
                return Ok(());
            };
            self.bytes -= held;
            self.count -= slots.len();
            let bytes = self.reserve(&message, 1).map_err(at)?;
            (message, bytes)
        } else {
            (message, bytes)
        };
        self.pending.push_back(Work {
            node,
            message,
            bytes,
        });
        Ok(())
    }

    fn reserve(&mut self, message: &Message, count: usize) -> Result<usize, Error> {
        self.count = checked_add(
            "pending branches",
            self.count,
            count,
            self.plan.limits.max_pending,
        )?;
        self.charge(message, count)
    }

    pub(super) fn complete(
        &mut self,
        node: &str,
        route: Option<Route>,
        message: Message,
    ) -> Result<(), Error> {
        checked_add(
            "completed branches",
            self.completed.len(),
            1,
            self.plan.limits.max_completions,
        )?;
        let bytes = self.charge(&message, 1)?;
        self.output.record(node, route.as_ref(), bytes)?;
        let node = node.to_owned();
        let completion = match route {
            Some(route) => Completion::Unhandled {
                node,
                route,
                message,
            },
            None => Completion::Complete { node, message },
        };
        // A lone result needs no spare capacity for later branches.
        if self.completed.is_empty() && self.count == 0 {
            self.completed = vec![completion];
        } else {
            self.completed.push(completion);
        }
        Ok(())
    }

    fn charge(&mut self, message: &Message, copies: usize) -> Result<usize, Error> {
        let size = message.size(self.plan.limits.max_message_bytes)?;
        let max = self.plan.limits.max_buffer_bytes;
        let added = size
            .checked_mul(copies)
            .ok_or_else(|| limit("buffer bytes", max, usize::MAX))?;
        self.bytes = checked_add("buffer bytes", self.bytes, added, max)?;
        Ok(size)
    }

    pub(super) fn finish(self, mut stats: Stats) -> Result<Output, Error> {
        self.joins.finish(self.plan)?;
        stats.completions = self.completed.len();
        self.output
            .finish(&self.plan.id, &stats)
            .map_err(|error| error.at("$"))?;
        Ok(Output::new(self.plan.id.clone(), stats, self.completed))
    }
}
