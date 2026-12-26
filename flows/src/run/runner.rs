use std::sync::Arc;

use super::{Input, Options, View, session};
use crate::{Error, Output, Plan};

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

    /// Returns the ceilings applied to input admission and execution.
    #[must_use]
    pub fn limits(&self) -> crate::limits::Run {
        self.plan.limits
    }

    /// Checks a borrowed input without consuming it or starting a component.
    ///
    /// Pass `&Message`, `&Input`, `&(Vars, Message)` or `(&Vars, &Message)`.
    /// Admission checks the pending slot, message and metadata depth,
    /// message and buffer bytes, then variable depths and map bytes.
    /// [`Self::check_batch`] applies the same check to each requested item.
    /// Execution checks the input again.
    ///
    /// ```
    /// # async fn submit(runner: &flows::Runner, vars: flows::Vars, message: flows::Message)
    /// #     -> Result<flows::Output, flows::Error> {
    /// runner.check((&vars, &message))?;
    /// runner.run((vars, message)).await
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the first admission failure at the entry node and step one.
    pub fn check<'a>(&self, input: impl Into<View<'a>>) -> Result<(), Error> {
        input.into().admit(&self.plan).map(drop)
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
        session::run(&self.plan, input.into(), options, session::Mode::Single).await
    }
}
