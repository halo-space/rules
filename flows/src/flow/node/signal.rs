use std::future::poll_fn;
use std::pin::pin;
use std::task::{Poll, Waker};

use super::Node;

impl Node<'_> {
    /// Waits for explicit cancellation. Without a token this stays pending.
    /// This allows a cooperative return in the cancellation poll. If the
    /// invocation remains pending the runner drops it. Expiry is independent.
    pub async fn cancelled(&self) {
        let mut waiter = pin!(self.options.cancelled());
        poll_fn(|cx| {
            if self.options.is_cancelled() {
                return Poll::Ready(());
            }
            // Direct awaits share the runner's subscription. A child with its
            // own waker (e.g. FuturesUnordered) needs a separate notification.
            if self
                .task
                .lock()
                .is_ok_and(|task| task.as_ref().is_some_and(|w| w.will_wake(cx.waker())))
            {
                Poll::Pending
            } else {
                waiter.as_mut().poll(cx)
            }
        })
        .await;
    }

    pub(crate) fn track(&self, waker: &Waker) {
        if let Ok(mut task) = self.task.lock() {
            match &mut *task {
                Some(previous) => previous.clone_from(waker),
                None => *task = Some(waker.clone()),
            }
        }
    }
}
