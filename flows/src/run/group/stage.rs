use super::Reply;
use crate::error::limit;
use crate::limits::{Run, checked_add};
use crate::{Emit, Error, Message, Outcome};

/// Charge a reply atomically. A failed group still reports the exact total
/// of all valid replies, independent of completion order.
pub(super) struct Stage<'a> {
    limits: &'a Run,
    bytes: Option<usize>,
    replies: Vec<Reply>,
}

impl<'a> Stage<'a> {
    pub(super) fn new(limits: &'a Run, count: usize) -> Self {
        Self {
            limits,
            bytes: Some(0),
            replies: Vec::with_capacity(count),
        }
    }

    pub(super) fn push(&mut self, mut reply: Reply) {
        // Only arithmetic overflow makes further contributions irrelevant.
        let Some(total) = self.bytes else { return };
        if let Ok(outcome) = &reply.result {
            let measured = match outcome {
                Outcome::Complete(message) => self.sum(std::iter::once(message)),
                Outcome::Emit(emits) => self.sum(emits.iter().map(Emit::message)),
            };
            match measured {
                Ok(bytes) => self.bytes = total.checked_add(bytes),
                Err(error) => reply.result = Err(error),
            }
        }
        if self.exceeded() {
            self.replies.clear();
        } else {
            self.replies.push(reply);
        }
    }

    fn sum<'m>(&self, messages: impl Iterator<Item = &'m Message>) -> Result<usize, Error> {
        let maximum = self.limits.max_message_bytes;
        let mut bytes = 0;
        for message in messages {
            // A bad tail invalidates even a prefix that would exceed the limit.
            let size = match message.count(maximum) {
                Some(size) => size,
                None if self.exceeded() => return Ok(0),
                // An individual error can still win. Preserve its first excessive
                // write and depth precedence by checking only this message.
                None => message.size(maximum)?,
            };
            bytes = checked_add("staged bytes", bytes, size, usize::MAX)?;
        }
        Ok(bytes)
    }

    fn exceeded(&self) -> bool {
        self.bytes
            .is_none_or(|total| total > self.limits.max_buffer_bytes)
    }

    pub(super) fn finish(mut self) -> Result<Vec<Reply>, Error> {
        if self.exceeded() {
            return Err(limit(
                "staged bytes",
                self.limits.max_buffer_bytes,
                self.bytes.unwrap_or(usize::MAX),
            ));
        }
        self.replies.sort_unstable_by_key(|reply| reply.step);
        Ok(self.replies)
    }
}

#[cfg(test)]
mod tests;
