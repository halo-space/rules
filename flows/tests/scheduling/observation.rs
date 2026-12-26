use std::sync::Mutex;

use flows::{Observer, error::Code, observer::Call, run::Cancellation};
use futures_util::StreamExt;
use pollster::block_on;

use super::*;

#[derive(Default)]
struct Log {
    starts: Mutex<Vec<(Option<usize>, usize)>>,
    finishes: Mutex<Vec<(usize, bool)>>,
    routes: Mutex<Vec<(usize, String, usize)>>,
    failures: Mutex<Vec<(Option<usize>, Error)>>,
}

impl Observer for Log {
    fn on_start(&self, call: Call<'_>) {
        self.starts
            .lock()
            .expect("starts")
            .push((call.item, call.step));
    }

    fn on_finish(&self, call: Call<'_>, result: Result<(), &Error>) {
        self.finishes
            .lock()
            .expect("finishes")
            .push((call.step, result.is_ok()));
    }

    fn on_route(&self, call: Call<'_>, route: &Route, targets: usize) {
        self.routes
            .lock()
            .expect("routes")
            .push((call.step, route.to_string(), targets));
    }

    fn on_error(&self, item: Option<usize>, error: &Error) {
        self.failures
            .lock()
            .expect("failures")
            .push((item, error.clone()));
    }
}

#[test]
fn completions_follow_the_components_and_routes_follow_fifo()
-> Result<(), Box<dyn std::error::Error>> {
    let probe = Arc::new(Probe::default());
    let runner = fan(probe.registry()?, Limits::default())?;
    let plain = block_on(runner.run_with(Message::new(1), options(2)))?;
    let log = Arc::new(Log::default());
    let report = block_on(runner.explain(Message::new(1), options(2).with_observer(log.clone())))?;
    assert_eq!(report.output, plain);
    let steps = report
        .steps
        .iter()
        .map(|s| (s.step, s.node.as_ref()))
        .collect::<Vec<_>>();
    assert_eq!(
        steps,
        [
            (1, "start"),
            (2, "a"),
            (3, "b"),
            (4, "c"),
            (5, "end"),
            (6, "end"),
            (7, "end")
        ]
    );
    assert!(Arc::ptr_eq(&report.steps[4].node, &report.steps[6].node));
    assert_eq!(
        &log.finishes.lock().expect("finishes")[..3],
        &[(1, true), (3, true), (2, true)]
    );
    assert_eq!(
        *log.routes.lock().expect("routes"),
        [
            (1, "next".into(), 3),
            (2, "next".into(), 1),
            (3, "next".into(), 1),
            (4, "next".into(), 1)
        ]
    );
    assert_eq!(log.starts.lock().expect("starts").len(), 7);
    assert_eq!(log.failures.lock().expect("failures").len(), 0);
    Ok(())
}

#[test]
fn failed_peers_return_one_error_and_no_later_steps() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("work", ["next"], |ctx, _| {
        Box::pin(async move {
            if ctx.id() == "a" {
                pause().await;
            }
            Err(Error::new(Code::ComponentExecution, "failed"))
        })
    })?;
    registry.bind("end", [], |_, _| panic!("no downstream work"))?;
    let runner = fan(registry, Limits::default())?;
    let log = Arc::new(Log::default());
    let failure = block_on(runner.explain(Message::new(1), options(2).with_observer(log.clone())))
        .expect_err("both failed");
    let error = block_on(runner.run_with(Message::new(1), options(2))).expect_err("plain failure");
    assert_eq!(failure.error, error);
    assert_eq!(
        failure.steps.iter().map(|s| s.step).collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert_eq!(
        *log.finishes.lock().expect("finishes"),
        [(1, true), (3, false), (2, false)]
    );
    assert_eq!(*log.failures.lock().expect("failures"), [(None, error)]);
    assert_eq!(log.routes.lock().expect("routes").len(), 1);
    Ok(())
}

#[test]
fn rejection_and_cancellation_do_not_create_phantom_steps() -> Result<(), Error> {
    let probe = Arc::new(Probe::default());
    let mut limits = Limits::default();
    limits.run.max_steps = 2;
    let runner = fan(probe.registry()?, limits)?;
    let token = Cancellation::new();
    token.cancel();
    for (opts, count, code) in [
        (options(3), 2, Code::ResourceLimitExceeded),
        (options(17), 0, Code::ResourceLimitExceeded),
        (options(2).with_cancellation(token), 0, Code::Cancelled),
    ] {
        let log = Arc::new(Log::default());
        let failure = block_on(runner.explain(Message::new(1), opts.with_observer(log.clone())))
            .expect_err("rejected");
        assert_eq!(failure.error.code(), code);
        assert_eq!(failure.steps.len(), count);
        assert_eq!(log.starts.lock().expect("starts").len(), count);
        assert_eq!(log.finishes.lock().expect("finishes").len(), count);
        assert_eq!(
            *log.failures.lock().expect("failures"),
            [(None, failure.error)]
        );
    }
    Ok(())
}

#[test]
fn batch_callbacks_identify_inputs_and_unhandled_routes() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("single", ["next"], |_, msg| {
        Box::pin(async move {
            if msg.payload() == &json!(1) {
                pause().await;
                return Err(Error::new(Code::ComponentExecution, "first"));
            }
            send(msg)
        })
    })?;
    let runner = Runner::build(
        json!({
            "id":"batch","entry":"a","nodes":[{"id":"a","kind":"single"}],"edges":[]
        }),
        &registry,
    )?;
    let log = Arc::new(Log::default());
    let batch = runner.batch(
        [Message::new(1), Message::new(2)],
        options(2).with_observer(log.clone()),
    )?;
    let results = block_on(batch.collect::<Vec<_>>());
    let error = results[0].as_ref().expect_err("first failed");
    assert!(results[1].is_ok());
    assert_eq!(
        *log.starts.lock().expect("starts"),
        [(Some(0), 1), (Some(1), 1)]
    );
    assert_eq!(*log.routes.lock().expect("routes"), [(1, "next".into(), 0)]);
    assert_eq!(
        *log.failures.lock().expect("failures"),
        [(Some(0), error.clone())]
    );
    Ok(())
}

#[test]
fn staging_failure_keeps_started_siblings_once() -> Result<(), Error> {
    let probe = Arc::new(Probe::default());
    let log = Arc::new(Log::default());
    let message = Message::new(1);
    let mut limits = Limits::default();
    limits.run.max_buffer_bytes = 3 * serde_json::to_vec(&message).expect("message").len();
    let runner = fan(probe.registry()?, limits)?;
    let failure = block_on(runner.explain(message, options(3).with_observer(log.clone())))
        .expect_err("staged outputs exceed the group budget");
    assert!(failure.error.message().contains("staged bytes"));
    assert_eq!(
        failure
            .steps
            .iter()
            .map(|s| (s.step, s.node.as_ref()))
            .collect::<Vec<_>>(),
        [(1, "start"), (2, "a"), (3, "b"), (4, "c")]
    );
    assert_eq!(log.starts.lock().expect("starts").len(), 4);
    assert_eq!(log.finishes.lock().expect("finishes").len(), 4);
    assert_eq!(
        *log.failures.lock().expect("errors"),
        [(None, failure.error)]
    );
    Ok(())
}

#[test]
fn explanations_share_node_names_but_keep_independent_steps()
-> Result<(), Box<dyn std::error::Error>> {
    let runner = fan(Arc::new(Probe::default()).registry()?, Limits::default())?;
    let first = block_on(runner.explain(Message::new(1), options(1)))?;
    let second = block_on(runner.explain(Message::new(2), options(2)))?;
    assert_eq!(first.steps.len(), first.output.stats().steps);
    assert_eq!(first.steps, second.steps);
    assert!(Arc::ptr_eq(&first.steps[0].node, &second.steps[0].node));
    assert_ne!(first.steps.as_ptr(), second.steps.as_ptr());
    Ok(())
}

#[test]
fn invalid_width_reports_once_before_opening_the_batch() -> Result<(), Error> {
    struct Unopened;

    impl IntoIterator for Unopened {
        type Item = Message;
        type IntoIter = std::iter::Empty<Message>;

        fn into_iter(self) -> Self::IntoIter {
            panic!("invalid width must be rejected before opening the source")
        }
    }

    let runner = fan(Arc::new(Probe::default()).registry()?, Limits::default())?;
    let log = Arc::new(Log::default());
    let Err(error) = runner.batch(Unopened, options(17).with_observer(log.clone())) else {
        panic!("width exceeds the plan ceiling");
    };
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(*log.failures.lock().expect("errors"), [(None, error)]);
    assert_eq!(log.starts.lock().expect("starts").len(), 0);
    Ok(())
}

#[test]
fn rejected_records_do_not_publish_routes_or_consume_the_next_items_budget() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("exit", ["next"], |_, message| {
        Box::pin(async move {
            if message.payload() == "many" {
                let emit = Emit::new(Route::new("next")?, Message::new(0));
                return Ok(Outcome::Emit(vec![emit; 128]));
            }
            send(message)
        })
    })?;
    let node = "n".repeat(65_536);
    let graph = json!({"id":"f","entry":node,"nodes":[{"id":node,"kind":"exit"}]});
    let mut limits = Limits::default();
    limits.run.max_output_bytes = 66_000;
    let runner = Runner::build_with(graph, &registry, limits)?;
    let log = Arc::new(Log::default());
    let options = options(2).with_observer(log.clone());
    let items = runner.batch([Message::new("many"), Message::new(1)], options)?;
    let results = block_on(items.collect::<Vec<_>>());
    let error = results[0].as_ref().expect_err("second record");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!((error.node(), error.step()), (Some(node.as_str()), Some(1)));
    assert!(error.message().contains("output bytes"));
    assert_eq!(results[1].as_ref().unwrap().completions().len(), 1);
    assert_eq!(*log.failures.lock().unwrap(), [(Some(0), error.clone())]);
    assert_eq!(log.routes.lock().unwrap().len(), 2);
    Ok(())
}
