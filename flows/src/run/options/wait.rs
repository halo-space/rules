use std::future::poll_fn;
use std::pin::pin;
use std::task::Poll;
use std::time::Instant;

use futures_timer::Delay;

use super::Options;
use crate::flow::{BoxFuture, Node};
use crate::{Error, Outcome};

impl Options {
    pub(in crate::run) async fn wait(
        &self,
        node: &Node<'_>,
        mut call: BoxFuture<'_>,
    ) -> Result<Outcome, Error> {
        if self.deadline.is_none() && self.cancellation.is_none() {
            return call.await;
        }

        let mut cancelled = pin!(self.cancelled());
        let mut timer = pin!(alarm(self.deadline));
        poll_fn(|cx| {
            // Never resume an expired call, even if the clock wake is late.
            if self.expired() {
                node.check()?;
            }
            if self.cancellation.is_some() {
                node.track(cx.waker());
            }
            // Give a component awaiting node.cancelled() its cooperative exit.
            if let Poll::Ready(result) = call.as_mut().poll(cx) {
                return Poll::Ready(result);
            }
            // Arm only on suspension. Both waits check for a signal that
            // arrived during the component poll or before registration.
            if cancelled.as_mut().poll(cx).is_ready() || timer.as_mut().poll(cx).is_ready() {
                node.check()?;
            }
            Poll::Pending
        })
        .await
    }
}

async fn alarm(deadline: Option<Instant>) {
    let Some(at) = deadline else {
        return std::future::pending().await;
    };
    loop {
        let now = Instant::now();
        if now >= at {
            return;
        }
        Delay::new(at - now).await;
    }
}
