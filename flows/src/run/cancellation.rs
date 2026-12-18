use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use event_listener::Event;

/// Cooperative cancellation shared by one or more Flow executions.
#[derive(Debug, Clone, Default)]
pub struct Cancellation(Arc<State>);

#[derive(Debug, Default)]
struct State {
    cancelled: AtomicBool,
    event: Event,
}

impl Cancellation {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Signals cancellation once and wakes all registered waiters.
    pub fn cancel(&self) {
        if !self.0.cancelled.swap(true, Ordering::AcqRel) {
            self.0.event.notify(usize::MAX);
        }
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.0.cancelled.load(Ordering::Acquire)
    }

    /// Resolves when cancelled, including if cancellation happened before
    /// polling. Dropping this future unregisters just this waiter.
    pub async fn cancelled(&self) {
        let listener = self.0.event.listen();
        // Register before reading the flag so a concurrent signal cannot
        // fall between the check and registration.
        if !self.is_cancelled() {
            listener.await;
        }
    }
}
