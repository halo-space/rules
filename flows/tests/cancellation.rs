use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context as Task, Wake, Waker};

use flows::run::{Cancellation, Options};
use flows::{Emit, Error, Message, Outcome, Registry, Route, Runner, error::Code};

#[derive(Default)]
struct Count(AtomicUsize);

impl Wake for Count {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn cancellation_wakes_each_live_waiter_once() {
    let token = Cancellation::new();
    let clone = token.clone();
    let mut a = pin!(token.cancelled());
    let mut b = pin!(clone.cancelled());
    let count = Arc::new(Count::default());
    let waker = Waker::from(count.clone());
    let mut cx = Task::from_waker(&waker);
    assert!(a.as_mut().poll(&mut cx).is_pending());
    assert!(b.as_mut().poll(&mut cx).is_pending());
    {
        let dropped = pin!(token.cancelled());
        assert!(dropped.poll(&mut cx).is_pending());
    }
    clone.cancel();
    token.cancel();
    assert_eq!(count.0.load(Ordering::Relaxed), 2);
    assert!(a.as_mut().poll(&mut cx).is_ready());
    assert!(b.as_mut().poll(&mut cx).is_ready());
    assert!(pin!(token.cancelled()).poll(&mut cx).is_ready());
}

#[test]
fn a_waiting_component_exits_without_dispatching_the_next_node() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("wait", ["next"], |ctx, message| {
        Box::pin(async move {
            ctx.cancelled().await;
            Ok(Outcome::Emit(vec![Emit::new(Route::new("next")?, message)]))
        })
    })?;
    registry.bind("end", [], |_, _| panic!("cancelled dispatch"))?;
    let source = r#"{"id":"wait","entry":"a","nodes":[{"id":"a","kind":"wait"},{"id":"b","kind":"end"}],
        "edges":[{"from":"a","to":"b","route":"next"}]}"#;
    let runner = Runner::build(source, &registry)?;
    let token = Cancellation::new();
    let options = Options::new().with_cancellation(token.clone());
    let mut run = pin!(runner.run_with(Message::new(1), options));
    let mut cx = Task::from_waker(Waker::noop());
    assert!(run.as_mut().poll(&mut cx).is_pending());
    token.cancel();
    let std::task::Poll::Ready(Err(error)) = run.as_mut().poll(&mut cx) else {
        panic!("expected cooperative exit")
    };
    assert_eq!(error.code(), Code::Cancelled);
    assert_eq!(error.node(), Some("a"));
    assert_eq!(error.step(), Some(1));
    Ok(())
}

fn silent() -> Result<Runner, Error> {
    let mut registry = Registry::new();
    registry.bind("read", [], |_, _| Box::pin(std::future::pending()))?;
    Runner::build(
        r#"{"id":"f","entry":"a","nodes":[{"id":"a","kind":"read"}]}"#,
        &registry,
    )
}

#[test]
fn a_silent_wait_follows_the_latest_waker_and_releases_it() -> Result<(), Error> {
    let runner = silent()?;
    let token = Cancellation::new();
    let first = Arc::new(Count::default());
    let last = Arc::new(Count::default());
    {
        let options = Options::new().with_cancellation(token.clone());
        let mut run = pin!(runner.run_with(Message::new(1), options));
        for signal in [&first, &last] {
            let waker = Waker::from(signal.clone());
            assert!(
                run.as_mut()
                    .poll(&mut Task::from_waker(&waker))
                    .is_pending()
            );
        }
        token.cancel();
        token.cancel();
        assert_eq!(first.0.load(Ordering::Relaxed), 0);
        assert_eq!(last.0.load(Ordering::Relaxed), 1);
        let std::task::Poll::Ready(Err(error)) = run.poll(&mut Task::from_waker(Waker::noop()))
        else {
            panic!("a silent wait must end on cancellation")
        };
        assert_eq!(error.code(), Code::Cancelled);
    }
    assert_eq!(Arc::strong_count(&first), 1);
    assert_eq!(Arc::strong_count(&last), 1);
    Ok(())
}

#[test]
fn nested_waiters_with_distinct_tasks_can_finish_cooperatively() -> Result<(), Error> {
    use futures_util::stream::{FuturesUnordered, StreamExt};
    let mut registry = Registry::new();
    let exits = Arc::new(AtomicUsize::new(0));
    let count = exits.clone();
    registry.bind("read", [], move |ctx, message| {
        let count = count.clone();
        Box::pin(async move {
            let mut children = FuturesUnordered::new();
            children.push(ctx.cancelled());
            children.push(ctx.cancelled());
            while children.next().await.is_some() {
                count.fetch_add(1, Ordering::Relaxed);
            }
            Ok(Outcome::Complete(message))
        })
    })?;
    let runner = Runner::build(
        r#"{"id":"f","entry":"a","nodes":[{"id":"a","kind":"read"}]}"#,
        &registry,
    )?;
    let token = Cancellation::new();
    let options = Options::new().with_cancellation(token.clone());
    let mut run = pin!(runner.run_with(Message::new(0), options));
    let mut cx = Task::from_waker(Waker::noop());
    assert!(run.as_mut().poll(&mut cx).is_pending());
    token.cancel();
    let std::task::Poll::Ready(Err(error)) = run.poll(&mut cx) else {
        panic!("cooperative wait must settle");
    };
    assert_eq!(error.code(), Code::Cancelled);
    assert_eq!(exits.load(Ordering::Relaxed), 2);
    Ok(())
}

#[test]
fn a_signal_during_the_first_poll_cannot_be_missed() -> Result<(), Error> {
    let token = Cancellation::new();
    let signal = token.clone();
    let mut registry = Registry::new();
    registry.bind("read", [], move |_, _| {
        let signal = signal.clone();
        Box::pin(async move {
            signal.cancel();
            std::future::pending().await
        })
    })?;
    let runner = Runner::build(
        r#"{"id":"f","entry":"a","nodes":[{"id":"a","kind":"read"}]}"#,
        &registry,
    )?;
    let options = Options::new().with_cancellation(token);
    let run = pin!(runner.run_with(Message::new(0), options));
    let std::task::Poll::Ready(Err(error)) = run.poll(&mut Task::from_waker(Waker::noop())) else {
        panic!("registration must see the earlier signal")
    };
    assert_eq!(error.code(), Code::Cancelled);
    Ok(())
}
