use crate::{Message, Vars};

/// One owned invocation. Variables are local to the run and never added to the message.
///
/// Pass a [`Message`] directly for empty variables, or `(Vars, Message)` for
/// per-item variables. Use `Input` explicitly to mix both forms in one batch.
/// To retain the input, pass `&input` to [`Runner::check`](crate::Runner::check)
/// or `&inputs` to [`Runner::check_batch`](crate::Runner::check_batch).
#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub vars: Vars,
    pub message: Message,
}

impl From<Message> for Input {
    fn from(message: Message) -> Self {
        Self {
            vars: Vars::new(),
            message,
        }
    }
}

impl From<(Vars, Message)> for Input {
    fn from((vars, message): (Vars, Message)) -> Self {
        Self { vars, message }
    }
}
