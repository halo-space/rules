use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use flows::{
    Error, Limits, Message, Observer, Outcome, Registry, Runner, Vars,
    error::Code,
    observer::Call,
    run::{Cancellation, Input, Options},
};
use futures_util::StreamExt;
use pollster::block_on;
use serde_json::{Value, json};

use super::{DEEP, MAX, arrays, depth_error, objects, options, single};

fn input(value: Value) -> (Vars, Message) {
    let vars = Vars::from(BTreeMap::from([
        ("first".into(), Value::Null),
        ("private".into(), value),
    ]));
    (vars, Message::new(1))
}

#[test]
fn roots_are_independent_and_never_charged_to_the_message() {
    let mut registry = Registry::new();
    registry
        .bind("work", [], |node, message| {
            assert_eq!(node.vars().get("a"), Some(&arrays(MAX)));
            assert_eq!(node.vars().get("b"), Some(&objects(MAX)));
            Box::pin(async move { Ok(Outcome::Complete(message)) })
        })
        .unwrap();
    let message = Message::new(1);
    let bytes = serde_json::to_vec(&message).unwrap().len();
    let mut limits = Limits::default();
    limits.run.max_message_bytes = bytes;
    limits.run.max_buffer_bytes = bytes;
    let runner = Runner::build_with(
        r#"{"id":"depth","entry":"start","nodes":[{"id":"start","kind":"work"}]}"#,
        &registry,
        limits,
    )
    .unwrap();
    let vars = || {
        Vars::from(BTreeMap::from([
            ("a".into(), arrays(MAX)),
            ("b".into(), objects(MAX)),
        ]))
    };
    let mut checks = runner.check_batch([(vars(), Message::new(1))]);
    assert_eq!(block_on(checks.next()), Some(Ok(())));
    let pair = (vars(), message);
    runner.check((&pair.0, &pair.1)).unwrap();
    runner.check(&pair).unwrap();
    let input = Input::from(pair);
    runner.check(&input).unwrap();
    let output = block_on(runner.run(input)).unwrap();
    assert_eq!(output.completions()[0].message(), &Message::new(1));
}

#[test]
fn deep_borrows_preserve_ownership_and_batch_priority() {
    for (pending, payload, metadata, resource) in [
        (0, DEEP, MAX + 1, "pending branches"),
        (1, DEEP, MAX + 1, "message depth"),
        (1, 0, DEEP, "metadata depth"),
        (1, 0, 0, "variable depth"),
    ] {
        let mut limits = Limits::default();
        limits.run.max_pending = pending;
        if payload > MAX || metadata > MAX {
            limits.run.max_message_bytes = 0;
            limits.run.max_buffer_bytes = 0;
        }
        limits.run.max_vars_bytes = 0;
        let runner = single(limits, |_| panic!("preflight called a component"));
        let vars = Vars::from(BTreeMap::from([("private".into(), arrays(DEEP))]));
        let message =
            Message::with_metadata(arrays(payload), [("key".into(), objects(metadata))].into());
        let error = runner.check((&vars, &message)).unwrap_err();
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!((error.node(), error.step()), (Some("start"), Some(1)));
        assert!(error.message().contains(resource), "{error}");

        let checked = block_on(runner.check_batch([(&vars, &message)]).next());
        assert_eq!(checked, Some(Err(error.clone())));
        let input = Input { vars, message };
        let checked = block_on(runner.check_batch([&input]).next());
        assert_eq!(checked, Some(Err(error.clone())));
        assert_eq!(runner.check(&input), Err(error.clone()));
        assert!(input.vars.get("private").unwrap().is_array());
        assert!(input.message.metadata().contains_key("key"));
        let mut checks = runner.check_batch([input]);
        assert_eq!(block_on(checks.next()), Some(Err(error)));
    }
}

#[test]
fn the_two_wire_objects_do_not_reduce_local_depth() {
    let runner = single(Limits::default(), Outcome::Complete);
    for depth in MAX - 2..=MAX {
        let wire = json!({"variables":{"x":arrays(depth),"y":objects(depth)}});
        let vars: Vars = serde_json::from_value(wire).unwrap();
        let bytes = serde_json::to_vec(&vars).unwrap();
        let encoded = rules::json::encode(&vars, bytes.len());
        let decoded = serde_json::from_slice::<Vars>(&bytes);
        if depth == MAX - 2 {
            assert_eq!(encoded.unwrap(), bytes);
            assert_eq!(decoded.unwrap(), vars);
        } else {
            assert_eq!(
                encoded.unwrap_err().location().unwrap().path(),
                "JSON depth"
            );
            assert!(decoded.unwrap_err().to_string().contains("recursion limit"));
        }
        let pair = (vars, Message::new(1));
        runner.check(&pair).unwrap();
        block_on(runner.run(pair)).unwrap();
    }
}

#[test]
fn decoded_values_are_checked_at_admission() {
    let wire = json!({"variables":{"x":arrays(MAX + 1)}});
    let vars: Vars = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(serde_json::to_value(&vars).unwrap(), wire);
    let runner = single(Limits::default(), |_| panic!("unexpected call"));
    let error = block_on(runner.run((vars, Message::new(1)))).unwrap_err();
    depth_error(&error, "variable depth", "start", Some(1));
}

#[derive(Default)]
struct Errors(Mutex<Vec<Option<usize>>>);

impl Observer for Errors {
    fn on_start(&self, call: Call<'_>) {
        assert_eq!(call.item, Some(1));
    }

    fn on_error(&self, item: Option<usize>, error: &Error) {
        depth_error(error, "variable depth", "start", Some(1));
        self.0.lock().unwrap().push(item);
    }
}

#[test]
fn rejection_precedes_invocation_and_explanation() {
    let runner = single(Limits::default(), |_| panic!("unexpected call"));
    let errors = Arc::new(Errors::default());
    let control = Options::new().with_observer(errors.clone());
    for value in [
        arrays(MAX + 1),
        objects(MAX + 1),
        arrays(DEEP),
        objects(DEEP),
    ] {
        let failure = block_on(runner.explain(input(value), control.clone())).unwrap_err();
        assert_eq!(failure.steps, []);
        let error = failure.error;
        depth_error(&error, "variable depth", "start", Some(1));
        assert!(!error.message().contains("private"));
        assert_eq!(error.info().node(), Some("start"));
        assert_eq!(error.info().step(), Some(1));
    }
    assert_eq!(*errors.0.lock().unwrap(), [None; 4]);
}

#[test]
fn checks_are_lazy_and_batch_failures_stay_local() {
    let runner = single(Limits::default(), Outcome::Complete);
    let items = || {
        [
            input(objects(MAX + 1)),
            input(Value::Null),
            input(arrays(DEEP)),
        ]
    };
    let pulled = Cell::new(0);
    let mut checks = runner.check_batch(
        items()
            .into_iter()
            .inspect(|_| pulled.set(pulled.get() + 1)),
    );
    assert_eq!(pulled.get(), 0);
    let error = block_on(checks.next()).unwrap().unwrap_err();
    assert_eq!(pulled.get(), 1);
    depth_error(&error, "variable depth", "start", Some(1));
    assert_eq!(block_on(checks.next()), Some(Ok(())));
    drop(checks);
    assert_eq!(pulled.get(), 2);

    let errors = Arc::new(Errors::default());
    let mut batch = runner
        .batch(items(), options(2).with_observer(errors.clone()))
        .unwrap();
    assert_eq!(block_on(batch.next()), Some(Err(error.clone())));
    let output = block_on(batch.next()).unwrap().unwrap();
    assert_eq!(output.stats().steps, 1);
    assert_eq!(block_on(batch.next()), Some(Err(error)));
    assert_eq!(*errors.0.lock().unwrap(), [Some(0), Some(2)]);
}

#[test]
fn earlier_rejections_and_unpolled_work_release_deep_variables() {
    let mut limits = Limits::default();
    limits.run.max_concurrency = 1;
    let runner = single(limits, |_| panic!("unexpected call"));
    let deep = || input(objects(DEEP));
    let invalid = || (deep().0, Message::new(arrays(MAX + 1)));
    let error = block_on(runner.run(invalid())).unwrap_err();
    depth_error(&error, "message depth", "start", Some(1));
    let mut checks = runner.check_batch([invalid()]);
    assert_eq!(block_on(checks.next()), Some(Err(error)));
    let error = block_on(runner.run_with(deep(), options(2))).unwrap_err();
    assert!(error.message().contains("concurrency"));
    assert!(runner.batch([deep()], options(2)).is_err());

    drop(runner.run(deep()));
    drop(runner.batch([deep()], Options::new()).unwrap());
    drop(runner.check_batch([deep()]));
}

#[test]
fn admission_precedes_cancellation() {
    let runner = single(Limits::default(), |_| panic!("unexpected call"));
    let token = Cancellation::new();
    token.cancel();
    let control = Options::new().with_cancellation(token);
    let error = block_on(runner.run_with(input(arrays(DEEP)), control.clone())).unwrap_err();
    depth_error(&error, "variable depth", "start", Some(1));
    let error = block_on(runner.run_with(input(arrays(MAX)), control)).unwrap_err();
    assert_eq!(error.code(), Code::Cancelled);
}
