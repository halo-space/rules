use std::sync::Arc;

use crate::error::Error;
use crate::{Context, Message, Output, Plan};

mod batch;
mod buffer;
mod cancellation;
mod dispatch;
mod explain;
mod group;
mod invoke;
mod joins;
mod options;
mod session;

pub use cancellation::Cancellation;
pub use options::Options;

#[derive(Debug, Clone)]
pub struct Runner {
    plan: Arc<Plan>,
}

impl Runner {
    #[must_use]
    pub fn new(plan: Plan) -> Self {
        Self {
            plan: Arc::new(plan),
        }
    }

    /// Returns the immutable limits compiled into this runner's plan.
    #[must_use]
    pub fn limits(&self) -> crate::Limits {
        self.plan.limits
    }

    /// Checks whether the initial message can be admitted before a component
    /// is called.
    ///
    /// This checks the serialized message size and one initial pending branch.
    /// It does not inspect component behavior, routes, joins, steps or
    /// completions.
    ///
    /// # Errors
    ///
    /// Returns an error when the message exceeds its size limit or the plan
    /// cannot admit the initial branch.
    pub fn check(&self, message: &Message) -> Result<(), Error> {
        let entry = &self.plan.nodes[self.plan.entry];
        crate::limits::check("pending branches", self.plan.limits.max_pending, 1)
            .map_err(|error| error.with_context(&entry.id, Some(1)))?;
        message
            .size(self.plan.limits.max_message_bytes)
            .map(|_| ())
            .map_err(|error| error.with_context(&entry.id, Some(1)))
    }

    /// Runs one message with an empty execution context.
    ///
    /// # Errors
    ///
    /// Returns an error when a component fails, violates its route contract, or
    /// execution exceeds configured limits.
    pub async fn run(&self, message: Message) -> Result<Output, Error> {
        self.run_with_options(Context::new(), message, Options::new())
            .await
    }

    /// Runs one message with caller-provided immutable context variables.
    ///
    /// # Errors
    ///
    /// Returns an error when a component fails, violates its route contract, or
    /// execution exceeds configured limits.
    pub async fn run_with(&self, context: Context, message: Message) -> Result<Output, Error> {
        self.run_with_options(context, message, Options::new())
            .await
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
    pub async fn run_with_options(
        &self,
        context: Context,
        message: Message,
        options: Options,
    ) -> Result<Output, Error> {
        session::Session::new(&self.plan, &context, &options, session::Mode::Single)
            .run(message)
            .await
    }
}
