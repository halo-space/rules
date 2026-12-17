use std::num::NonZeroUsize;
use std::time::Instant;

use super::cancellation::Cancellation;

/// Optional execution controls for one Flow run.
#[derive(Debug, Clone)]
pub struct Options {
    concurrency: NonZeroUsize,
    deadline: Option<Instant>,
    cancellation: Option<Cancellation>,
}

impl Default for Options {
    fn default() -> Self {
        Self::new()
    }
}

impl Options {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            concurrency: NonZeroUsize::MIN,
            deadline: None,
            cancellation: None,
        }
    }

    /// Sets the maximum number of concurrent branches, or messages in a batch.
    /// Defaults to one. The plan's `max_concurrency` is a hard upper bound.
    #[must_use]
    pub const fn with_concurrency(mut self, width: NonZeroUsize) -> Self {
        self.concurrency = width;
        self
    }

    pub(super) fn width(&self, limits: &crate::Limits) -> Result<usize, crate::Error> {
        let width = self.concurrency.get();
        crate::limits::check("concurrency", limits.max_concurrency, width)?;
        Ok(width)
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
