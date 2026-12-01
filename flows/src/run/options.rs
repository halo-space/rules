use std::time::Instant;

use super::cancellation::Cancellation;

/// Optional execution controls for one Flow run.
#[derive(Debug, Clone, Default)]
pub struct Options {
    deadline: Option<Instant>,
    cancellation: Option<Cancellation>,
}

impl Options {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            deadline: None,
            cancellation: None,
        }
    }

    #[must_use]
    pub const fn with_deadline(mut self, deadline: Instant) -> Self {
        self.deadline = Some(deadline);
        self
    }

    #[must_use]
    pub fn with_cancellation(mut self, cancellation: Cancellation) -> Self {
        self.cancellation = Some(cancellation);
        self
    }

    pub(crate) fn check(&self, node: &str, step: usize) -> Result<(), crate::Error> {
        if self
            .cancellation
            .as_ref()
            .is_some_and(Cancellation::is_cancelled)
        {
            return Err(crate::Error::new(
                crate::ErrorCode::Cancelled,
                "flow execution was cancelled",
            )
            .with_context(node, Some(step)));
        }
        if self
            .deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            return Err(crate::Error::new(
                crate::ErrorCode::DeadlineExceeded,
                "flow execution deadline exceeded",
            )
            .with_context(node, Some(step)));
        }
        Ok(())
    }
}
