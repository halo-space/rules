use std::future::{Future, pending};
use std::pin::pin;
use std::sync::{Arc, mpsc};
use std::task::{Context, Poll, Wake, Waker};
use std::time::{Duration, Instant};

use flows::{
    Message, Registry, Runner,
    error::{Code, Info},
    run::{Cancellation, Options},
};

struct Signal(mpsc::Sender<()>);

impl Wake for Signal {
    fn wake(self: Arc<Self>) {
        let _ = self.0.send(());
    }
}

#[test]
fn a_silent_call_wakes_without_an_executor_timer() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = Registry::new();
    registry.bind("read", [], |_, _| Box::pin(pending()))?;
    let runner = Runner::build(
        r#"{"id":"f","entry":"a","nodes":[{"id":"a","kind":"read"}]}"#,
        &registry,
    )?;

    for code in [Code::DeadlineExceeded, Code::Cancelled] {
        let token = Cancellation::new();
        let mut options = Options::new().with_cancellation(token.clone());
        let at = Instant::now() + Duration::from_millis(75);
        if code == Code::DeadlineExceeded {
            options = options.with_deadline(at);
        }
        let (tx, rx) = mpsc::channel();
        let waker = Waker::from(Arc::new(Signal(tx)));
        let mut cx = Context::from_waker(&waker);
        let mut run = pin!(runner.run_with(Message::new(0), options));
        assert!(run.as_mut().poll(&mut cx).is_pending());
        if code == Code::Cancelled {
            token.cancel();
        }
        rx.recv_timeout(Duration::from_secs(5))?;
        if code == Code::DeadlineExceeded {
            assert!(Instant::now() >= at);
            assert!(!token.is_cancelled());
        }
        let Poll::Ready(Err(error)) = run.poll(&mut cx) else {
            panic!("the control wake must finish the call");
        };
        let info: Info = serde_json::from_slice(&serde_json::to_vec(&error.info())?)?;
        assert_eq!(info, error.info());
        assert_eq!(info.code(), code);
        assert_eq!((info.node(), info.step()), (Some("a"), Some(1)));
    }
    Ok(())
}
