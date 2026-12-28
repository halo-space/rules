use crate::Observer;
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::Instant;

use super::cancellation::Cancellation;

mod wait;

/// Optional execution controls for one Flow run.
#[derive(Clone)]
pub struct Options {
    concurrency: NonZeroUsize,
    deadline: Option<Instant>,
    cancellation: Option<Cancellation>,
    pub(super) observer: Option<Arc<dyn Observer>>,
}

impl std::fmt::Debug for Options {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Options")
            .field("concurrency", &self.concurrency)
            .field("deadline", &self.deadline)
            .field("cancellation", &self.cancellation)
            .field("observer", &self.observer.is_some())
            .finish()
    }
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
            observer: None,
        }
    }

    /// Sets the maximum number of concurrent branches, or messages in a batch.
    /// Defaults to one. The plan's `max_concurrency` is a hard upper bound.
    #[must_use]
    pub const fn with_concurrency(mut self, width: NonZeroUsize) -> Self {
        self.concurrency = width;
        self
    }

    pub(super) fn width(&self, limits: &crate::limits::Run) -> Result<usize, crate::Error> {
        let width = self.concurrency.get();
        crate::limits::check("concurrency", limits.max_concurrency, width)?;
        Ok(width)
    }

    /// Sets one absolute deadline across branches and batch items. Suspended
    /// calls are woken and dropped at expiry. A blocking poll cannot be preempted.
    #[must_use]
    pub const fn with_deadline(mut self, deadline: Instant) -> Self {
        self.deadline = Some(deadline);
        self
    }

    /// Wakes suspended calls on explicit cancellation. The token is shared
    /// by clones of these options and is never signalled by deadline expiry.
    #[must_use]
    pub fn with_cancellation(mut self, cancellation: Cancellation) -> Self {
        self.cancellation = Some(cancellation);
        self
    }

    /// Registers synchronous lifecycle callbacks shared by all items of a batch.
    #[must_use]
    pub fn with_observer(mut self, observer: Arc<dyn Observer>) -> Self {
        self.observer = Some(observer);
        self
    }

    pub(super) fn failed(&self, item: Option<usize>, error: &crate::Error) {
        if let Some(observer) = &self.observer {
            observer.on_error(item, error);
        }
    }

    pub(crate) async fn cancelled(&self) {
        match &self.cancellation {
            Some(token) => token.cancelled().await,
            None => std::future::pending().await,
        }
    }

    pub(super) fn expired(&self) -> bool {
        self.deadline.is_some_and(|at| Instant::now() >= at)
    }

    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancellation
            .as_ref()
            .is_some_and(Cancellation::is_cancelled)
    }

    pub(crate) fn check(&self, node: &str, step: usize) -> Result<(), crate::Error> {
        if self.is_cancelled() {
            return Err(crate::Error::new(
                crate::error::Code::Cancelled,
                "flow execution was cancelled",
            )
            .with_context(node, Some(step)));
        }
        if self.expired() {
            return Err(crate::Error::new(
                crate::error::Code::DeadlineExceeded,
                "flow execution deadline exceeded",
            )
            .with_context(node, Some(step)));
        }
        Ok(())
    }
}
