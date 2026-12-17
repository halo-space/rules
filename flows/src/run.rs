use std::sync::Arc;

use crate::error::Error;
use crate::{Context, Message, Output, Plan};

mod batch;
mod buffer;
mod cancellation;
mod dispatch;
mod group;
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
        let width = options.width(&self.plan.limits)?;
        session::Session::new(&self.plan, &context, &options)
            .run(message, width)
            .await
    }
}
