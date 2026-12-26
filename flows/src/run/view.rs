use super::{Input, buffer::Buffer};
use crate::{Error, Message, Plan, Vars};

/// Borrowed input for [`Runner::check`](crate::Runner::check) and
/// [`Runner::check_batch`](crate::Runner::check_batch).
///
/// Pass `&Message`, `&Input`, `&(Vars, Message)` or `(&Vars, &Message)`
/// directly. The view only borrows the original values.
#[derive(Debug, Clone, Copy)]
pub struct View<'a> {
    vars: &'a Vars,
    message: &'a Message,
}

impl<'a> From<&'a Message> for View<'a> {
    fn from(message: &'a Message) -> Self {
        static EMPTY: Vars = Vars::new();
        Self {
            vars: &EMPTY,
            message,
        }
    }
}

impl<'a> From<&'a Input> for View<'a> {
    fn from(input: &'a Input) -> Self {
        Self::from((&input.vars, &input.message))
    }
}

impl<'a> From<&'a (Vars, Message)> for View<'a> {
    fn from((vars, message): &'a (Vars, Message)) -> Self {
        Self { vars, message }
    }
}

impl<'a> From<(&'a Vars, &'a Message)> for View<'a> {
    fn from((vars, message): (&'a Vars, &'a Message)) -> Self {
        Self { vars, message }
    }
}

impl View<'_> {
    /// Reserve the message first. Variables belong to the run, never to its queue.
    pub(super) fn admit(self, plan: &Plan) -> Result<Buffer<'_>, Error> {
        let entry = |error: Error| error.with_context(&plan.nodes[plan.entry].id, Some(1));
        let buffer = Buffer::new(plan, self.message).map_err(entry)?;
        self.vars.check(plan.limits.max_vars_bytes).map_err(entry)?;
        Ok(buffer)
    }
}
