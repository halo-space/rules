use std::sync::Arc;

use super::{Input, Options, buffer::Buffer, session};
use crate::{Error, Message, Output, Plan};

/// A reusable handle to a compiled graph. Clones share the plan and its components.
#[derive(Debug, Clone)]
pub struct Runner {
    pub(super) plan: Arc<Plan>,
}

impl Runner {
    /// Returns the graph identifier from the definition.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.plan.id
    }

    /// Returns the ceilings applied to message admission and execution.
    #[must_use]
    pub fn limits(&self) -> crate::limits::Run {
        self.plan.limits
    }

    /// Checks whether the initial message can be admitted before a component
    /// is called.
    ///
    /// This borrows the message and checks payload and metadata depth,
    /// serialized size, one pending branch and its buffer bytes.
    /// It does not inspect component behavior, routes, joins, steps or
    /// completions.
    ///
    /// # Errors
    ///
    /// Returns an error when a depth or size limit is exceeded or the plan
    /// cannot reserve the initial branch and its buffer space.
    pub fn check(&self, message: &Message) -> Result<(), Error> {
        Buffer::admit(&self.plan, message).map(drop)
    }

    /// Runs a message or a `(Vars, Message)` pair with default controls.
    ///
    /// # Errors
    ///
    /// Returns an error on component failure, invalid routing or a limit violation.
    pub async fn run(&self, input: impl Into<Input>) -> Result<Output, Error> {
        self.run_with(input, Options::new()).await
    }

    /// Runs one message with optional concurrency, deadline and cancellation controls.
    ///
    /// Ready branches are polled in bounded groups. Dispatch waits for the
    /// group and follows logical step order, including when calls fail.
    ///
    /// # Errors
    ///
    /// Returns an error when a component fails, a route is invalid, a limit is
    /// exceeded, the deadline elapses, or the cancellation token is cancelled.
    pub async fn run_with(
        &self,
        input: impl Into<Input>,
        options: Options,
    ) -> Result<Output, Error> {
        let Input { vars, message } = input.into();
        session::Session::new(&self.plan, &vars, &options, session::Mode::Single)
            .run(message)
            .await
    }
}
