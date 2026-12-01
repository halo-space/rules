use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// Cooperative cancellation shared by one or more Flow executions.
#[derive(Debug, Clone, Default)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}

/// Optional execution controls for a Flow run.
#[derive(Debug, Clone, Default)]
pub struct RunOptions {
    deadline: Option<Instant>,
    cancellation: Option<CancellationToken>,
}

impl RunOptions {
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
    pub fn with_cancellation(mut self, cancellation: CancellationToken) -> Self {
        self.cancellation = Some(cancellation);
        self
    }

    pub(crate) fn check(&self, node: &str, step: usize) -> Result<(), crate::Error> {
        if self
            .cancellation
            .as_ref()
            .is_some_and(CancellationToken::is_cancelled)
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
