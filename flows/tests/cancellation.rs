use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context as Task, Wake, Waker};

use flows::run::{Cancellation, Options};
use flows::{Context, Emit, Error, Message, Outcome, Plan, Registry, Route, Runner, error::Code};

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
    let mut a = Box::pin(token.cancelled());
    let mut b = Box::pin(clone.cancelled());
    let mut dropped = Box::pin(token.cancelled());
    let count = Arc::new(Count::default());
    let waker = Waker::from(count.clone());
    let mut cx = Task::from_waker(&waker);
    assert!(a.as_mut().poll(&mut cx).is_pending());
    assert!(b.as_mut().poll(&mut cx).is_pending());
    assert!(dropped.as_mut().poll(&mut cx).is_pending());
    drop(dropped);
    clone.cancel();
    token.cancel();
    assert_eq!(count.0.load(Ordering::Relaxed), 2);
    assert!(a.as_mut().poll(&mut cx).is_ready());
    assert!(b.as_mut().poll(&mut cx).is_ready());
    assert!(
        Box::pin(token.cancelled())
            .as_mut()
            .poll(&mut cx)
            .is_ready()
    );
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
    let runner = Runner::new(Plan::from_json(source, &registry)?);
    let token = Cancellation::new();
    let options = Options::new().with_cancellation(token.clone());
    let mut run = Box::pin(runner.run_with_options(Context::new(), Message::new(1), options));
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
