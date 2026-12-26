use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

use flows::{
    Error, Message, Outcome, Registry, Runner,
    error::Code,
    run::{Cancellation, Options},
};
use futures_util::Stream;
use pollster::block_on;
use serde_json::Value;

use super::rounds;

#[derive(Default)]
struct Signal(AtomicUsize);

impl Wake for Signal {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

fn build(live: &Arc<()>) -> Result<Runner, Error> {
    let mut registry = Registry::new();
    let live = Arc::downgrade(live);
    registry.bind("work", [], move |ctx, message| {
        let lease = live.upgrade().expect("test owner still alive");
        Box::pin(async move {
            if message.payload().is_null() {
                ctx.cancelled().await;
                ctx.check()?;
            }
            drop(lease);
            Ok(Outcome::Complete(message))
        })
    })?;
    Runner::build(
        r#"{"id":"run","entry":"a","nodes":[{"id":"a","kind":"work"}]}"#,
        &registry,
    )
}

#[test]
fn cancellation_is_scoped_to_its_token() -> Result<(), Error> {
    let live = Arc::new(());
    let runner = build(&live)?;
    for id in 0..rounds() {
        let token = Cancellation::new();
        let options = Options::new().with_cancellation(token.clone());
        let signal = Arc::new(Signal::default());
        let error = {
            let waker = Waker::from(signal.clone());
            let mut cx = Context::from_waker(&waker);
            let mut run = pin!(runner.run_with(Message::new(Value::Null), options.clone()));
            assert!(run.as_mut().poll(&mut cx).is_pending());
            assert_eq!(Arc::strong_count(&live), 2);
            token.cancel();
            token.cancel();
            assert_eq!(signal.0.load(Ordering::Relaxed), 1);
            let Poll::Ready(Err(error)) = run.poll(&mut cx) else {
                panic!("cancelled run must finish")
            };
            error
        };
        assert_eq!(error.code(), Code::Cancelled);
        assert_eq!((error.node(), error.step()), (Some("a"), Some(1)));
        assert_eq!(Arc::strong_count(&signal), 1);
        assert_eq!(
            block_on(runner.run_with(Message::new(id), options)).unwrap_err(),
            error
        );
        let fresh = Options::new().with_cancellation(Cancellation::new());
        let output = block_on(runner.run_with(Message::new(id), fresh))?;
        assert_eq!(output.completions()[0].message().payload(), id);
        assert_eq!(Arc::strong_count(&live), 1);
    }
    Ok(())
}

#[test]
fn dropping_a_batch_releases_waiters_before_cancellation() -> Result<(), Error> {
    let live = Arc::new(());
    let runner = build(&live)?;
    let token = Cancellation::new();
    let signal = Arc::new(Signal::default());
    for _ in 0..rounds() {
        {
            let waker = Waker::from(signal.clone());
            let mut cx = Context::from_waker(&waker);
            let options = Options::new()
                .with_concurrency(4.try_into().expect("positive width"))
                .with_cancellation(token.clone());
            let messages = (0..8).map(|_| Message::new(Value::Null));
            let batch = pin!(runner.batch(messages, options)?);
            assert!(batch.poll_next(&mut cx).is_pending());
            assert_eq!(Arc::strong_count(&live), 5);
        }
        assert_eq!(Arc::strong_count(&live), 1);
        assert_eq!(Arc::strong_count(&signal), 1);
    }
    let before = signal.0.load(Ordering::Relaxed);
    token.cancel();
    assert_eq!(signal.0.load(Ordering::Relaxed), before);
    Ok(())
}
