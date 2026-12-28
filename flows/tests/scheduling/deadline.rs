use std::future::{Future, pending};
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};
use std::task::{Context, Wake, Waker};
use std::time::{Duration, Instant};

use flows::{Observer, error::Code, observer::Call, run::Cancellation};
use futures_util::StreamExt;

use super::*;

struct Signal(mpsc::Sender<()>);

impl Wake for Signal {
    fn wake(self: Arc<Self>) {
        let _ = self.0.send(());
    }
}

// Drive only in response to real wakes. A regression must fail, not hang CI.
fn drive<T>(future: impl Future<Output = T>) -> T {
    let mut task = pin!(future);
    let (tx, rx) = mpsc::channel();
    let waker = Waker::from(Arc::new(Signal(tx)));
    let mut cx = Context::from_waker(&waker);
    let stop = Instant::now() + Duration::from_secs(5);
    loop {
        if let Poll::Ready(result) = task.as_mut().poll(&mut cx) {
            return result;
        }
        let left = stop
            .checked_duration_since(Instant::now())
            .expect("no busy polling");
        rx.recv_timeout(left).expect("runner must schedule a wake");
    }
}

fn deadline(width: usize) -> Options {
    options(width).with_deadline(Instant::now() + Duration::from_millis(80))
}

#[derive(Default)]
struct Log {
    finishes: Mutex<Vec<(usize, Option<Code>)>>,
    errors: Mutex<Vec<(Option<usize>, Code)>>,
}

impl Observer for Log {
    fn on_finish(&self, call: Call<'_>, result: Result<(), &Error>) {
        self.finishes
            .lock()
            .unwrap()
            .push((call.step, result.err().map(Error::code)));
    }

    fn on_error(&self, item: Option<usize>, error: &Error) {
        self.errors.lock().unwrap().push((item, error.code()));
    }
}

#[test]
fn expiry_drops_the_call_before_repoll_and_keeps_effects_and_location() -> Result<(), Error> {
    let live = Arc::new(());
    let lease = Arc::downgrade(&live);
    let effects = Arc::new(AtomicUsize::new(0));
    let writes = effects.clone();
    let mut registry = Registry::new();
    registry.bind("work", ["next"], move |_, _| {
        let held = lease.upgrade().unwrap();
        let writes = writes.clone();
        Box::pin(async move {
            poll_fn(|_| {
                assert_eq!(Arc::strong_count(&held), 2);
                assert_eq!(writes.fetch_add(1, Ordering::SeqCst), 0);
                Poll::Pending
            })
            .await
        })
    })?;
    registry.bind("end", [], |_, _| panic!("no downstream call"))?;
    let runner = fan(registry, Limits::default())?;
    let log = Arc::new(Log::default());
    let token = Cancellation::new();
    let control = deadline(1)
        .with_cancellation(token.clone())
        .with_observer(log.clone());
    let failure = drive(runner.explain(Message::new(1), control)).unwrap_err();
    assert_eq!(failure.error.code(), Code::DeadlineExceeded);
    assert_eq!(
        (failure.error.node(), failure.error.step()),
        (Some("a"), Some(2))
    );
    assert_eq!(failure.steps.len(), 2);
    assert_eq!(effects.load(Ordering::SeqCst), 1);
    assert_eq!(Arc::strong_count(&live), 1);
    assert!(!token.is_cancelled());
    assert_eq!(
        *log.finishes.lock().unwrap(),
        [(1, None), (2, Some(Code::DeadlineExceeded))]
    );
    assert_eq!(
        *log.errors.lock().unwrap(),
        [(None, Code::DeadlineExceeded)]
    );
    Ok(())
}

#[test]
fn a_stalled_sibling_settles_without_losing_the_earlier_failure() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("work", ["next"], |ctx, message| {
        Box::pin(async move {
            match ctx.step() {
                2 => Err(Error::new(Code::ComponentExecution, "earlier")),
                3 => pending().await,
                _ => send(message),
            }
        })
    })?;
    registry.bind("end", [], |_, _| panic!("no dispatch after failure"))?;
    let runner = fan(registry, Limits::default())?;
    let log = Arc::new(Log::default());
    let failure =
        drive(runner.explain(Message::new(1), deadline(3).with_observer(log.clone()))).unwrap_err();
    assert_eq!(failure.error.code(), Code::ComponentExecution);
    assert_eq!(
        (failure.error.node(), failure.error.step()),
        (Some("a"), Some(2))
    );
    assert_eq!(failure.steps.len(), 4);
    assert_eq!(
        *log.finishes.lock().unwrap(),
        [
            (1, None),
            (2, Some(Code::ComponentExecution)),
            (4, None),
            (3, Some(Code::DeadlineExceeded))
        ]
    );
    assert_eq!(
        *log.errors.lock().unwrap(),
        [(None, Code::ComponentExecution)]
    );
    Ok(())
}

#[test]
fn a_ready_peer_does_not_take_the_stalled_branch_location() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("work", ["next"], |ctx, message| {
        Box::pin(async move {
            if ctx.id() == "a" {
                return send(message);
            }
            pending().await
        })
    })?;
    registry.bind("end", [], |_, _| panic!("expired group must not dispatch"))?;
    let runner = fan(registry, Limits::default())?;
    let error = drive(runner.run_with(Message::new(1), deadline(3))).unwrap_err();
    assert_eq!(error.code(), Code::DeadlineExceeded);
    assert_eq!((error.node(), error.step()), (Some("b"), Some(3)));
    Ok(())
}

#[test]
fn a_batch_keeps_completed_items_and_the_original_deadline() -> Result<(), Error> {
    let calls = Arc::new(AtomicUsize::new(0));
    let starts = calls.clone();
    let mut registry = Registry::new();
    registry.bind("work", [], move |_, message| {
        starts.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move {
            if message.payload() == 0 {
                pending::<()>().await;
            }
            Ok(Outcome::Complete(message))
        })
    })?;
    let runner = Runner::build(
        r#"{"id":"f","entry":"a","nodes":[{"id":"a","kind":"work"}]}"#,
        &registry,
    )?;
    let log = Arc::new(Log::default());
    let batch = runner.batch(
        (0..3).map(Message::new),
        deadline(2).with_observer(log.clone()),
    )?;
    let results = drive(batch.collect::<Vec<_>>());
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(
        results[0].as_ref().unwrap_err().code(),
        Code::DeadlineExceeded
    );
    assert_eq!(
        results[1].as_ref().unwrap().completions()[0]
            .message()
            .payload(),
        1
    );
    assert_eq!(
        results[2].as_ref().unwrap_err().code(),
        Code::DeadlineExceeded
    );
    assert_eq!(
        *log.errors.lock().unwrap(),
        [
            (Some(0), Code::DeadlineExceeded),
            (Some(2), Code::DeadlineExceeded)
        ]
    );
    assert_eq!(drive(runner.run(Message::new(2)))?.stats().steps, 1);
    Ok(())
}

fn stalled() -> Result<Runner, Error> {
    let mut registry = Registry::new();
    registry.bind("work", [], |_, _| Box::pin(pending()))?;
    Runner::build(
        r#"{"id":"f","entry":"a","nodes":[{"id":"a","kind":"work"}]}"#,
        &registry,
    )
}

#[test]
fn cancellation_wins_when_both_controls_are_visible_at_resume() -> Result<(), Error> {
    let runner = stalled()?;
    let token = Cancellation::new();
    let control = deadline(1).with_cancellation(token.clone());
    let (tx, rx) = mpsc::channel();
    let waker = Waker::from(Arc::new(Signal(tx)));
    let mut cx = Context::from_waker(&waker);
    let mut run = pin!(runner.run_with(Message::new(1), control));
    assert!(run.as_mut().poll(&mut cx).is_pending());
    rx.recv_timeout(Duration::from_secs(5))
        .expect("deadline wake");
    token.cancel();
    let Poll::Ready(Err(error)) = run.poll(&mut cx) else {
        panic!("the expired call must settle")
    };
    assert_eq!(error.code(), Code::Cancelled);
    Ok(())
}

#[test]
fn dropping_suspended_calls_detaches_both_wakes() -> Result<(), Error> {
    let runner = stalled()?;
    let token = Cancellation::new();
    let (tx, rx) = mpsc::channel();
    {
        let control = options(1)
            .with_deadline(Instant::now() + Duration::from_secs(3600))
            .with_cancellation(token.clone());
        let waker = Waker::from(Arc::new(Signal(tx)));
        let mut cx = Context::from_waker(&waker);
        let task = pin!(runner.run_with(Message::new(0), control));
        assert!(task.poll(&mut cx).is_pending());
    }
    assert!(!token.is_cancelled());
    token.cancel();
    // The timer driver can finish deregistration on another thread.
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(5)),
        Err(mpsc::RecvTimeoutError::Disconnected)
    );
    Ok(())
}
