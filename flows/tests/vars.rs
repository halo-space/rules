use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use flows::{
    Error, Limits, Message, Observer, Outcome, Registry, Runner, Vars,
    error::Code,
    observer::Call,
    run::{Cancellation, Input, Options},
};
use futures_util::StreamExt;
use pollster::block_on;
use serde_json::{Value, json};

#[path = "vars/wire.rs"]
mod wire;

fn runner(limits: Limits) -> Runner {
    let mut registry = Registry::new();
    registry
        .bind("echo", [], |_, message| {
            Box::pin(async move { Ok(Outcome::Complete(message)) })
        })
        .unwrap();
    Runner::build_with(
        r#"{"id":"vars","entry":"start","nodes":[{"id":"start","kind":"echo"}]}"#,
        &registry,
        limits,
    )
    .unwrap()
}

fn budget(max: usize) -> Limits {
    let mut limits = Limits::default();
    limits.run.max_vars_bytes = max;
    limits
}

fn input(vars: Vars) -> (Vars, Message) {
    (vars, Message::new(1))
}

fn private() -> Vars {
    Vars::from(BTreeMap::from([("private".into(), json!("secret"))]))
}

fn rejected(error: &Error) {
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!((error.node(), error.step()), (Some("start"), Some(1)));
    assert!(error.message().contains("variable bytes"));
    assert!(!error.message().contains("private"));
    assert!(!error.message().contains("secret"));
}

#[test]
fn counts_the_compact_map_including_escaped_keys_and_values() {
    let vars: Vars = serde_json::from_value(json!({"variables":{
        "私\n\"\\": ["💡", {"key":"a\tb"}], "private": "secret", "z": null
    }}))
    .unwrap();
    let bytes = serde_json::to_vec(vars.values()).unwrap().len();
    for max in [bytes - 1, bytes, bytes + 1, usize::MAX] {
        let runner = runner(budget(max));
        assert_eq!(runner.limits().max_vars_bytes, max);
        let pair = input(vars.clone());
        let check = runner.check(&pair);
        let checked = block_on(runner.check_batch([&pair]).next());
        assert_eq!(checked, Some(check.clone()));
        let result = block_on(runner.run(pair)).map(drop);
        assert_eq!(check, result);
        if max < bytes {
            let error = result.unwrap_err();
            rejected(&error);
            assert!(error.message().contains(&format!("actual {bytes}")));
        } else {
            result.unwrap();
        }
    }
}

#[test]
fn zero_disables_only_nonempty_maps() {
    let runner = runner(budget(0));
    runner.check(&Message::new(1)).unwrap();
    block_on(runner.run(Message::new(1))).unwrap();
    let decoded: Vars = serde_json::from_str(r#"{"variables":{}}"#).unwrap();
    for vars in [Vars::new(), decoded] {
        let empty = input(vars);
        runner.check(&empty).unwrap();
        block_on(runner.run(empty)).unwrap();
    }
    let vars = Vars::from(BTreeMap::from([(String::new(), Value::Null)]));
    rejected(&block_on(runner.run(input(vars))).unwrap_err());
}

#[test]
fn default_applies_to_the_whole_table() {
    let runner = runner(Limits::default());
    let max = runner.limits().max_vars_bytes;
    assert_eq!(max, 1024 * 1024);
    let overhead = r#"{"a":"","b":""}"#.len();
    for extra in 0..=1 {
        let vars = Vars::from(BTreeMap::from([
            ("a".into(), Value::String("x".repeat(max / 2))),
            (
                "b".into(),
                Value::String("y".repeat(max / 2 - overhead + extra)),
            ),
        ]));
        let result = block_on(runner.run(input(vars)));
        if extra == 0 {
            result.unwrap();
        } else {
            rejected(&result.unwrap_err());
        }
    }
}

#[test]
fn initial_message_and_all_depth_checks_take_precedence() {
    let deep = (0..128).fold(Value::Null, |value, _| Value::Array(vec![value]));
    let vars = Vars::from(BTreeMap::from([
        ("a".into(), json!("already too large")),
        ("z".into(), deep),
    ]));
    for (message, buffer, resource) in [
        (0, 0, "message bytes"),
        (100, 0, "buffer bytes"),
        (100, 100, "variable depth"),
    ] {
        let mut limits = budget(0);
        limits.run.max_message_bytes = message;
        limits.run.max_buffer_bytes = buffer;
        let runner = runner(limits);
        let pair = input(vars.clone());
        let error = runner.check(&pair).unwrap_err();
        assert!(error.message().contains(resource));
        assert_eq!(
            block_on(runner.run(input(vars.clone()))).unwrap_err(),
            error
        );
        let borrowed = block_on(runner.check_batch([&pair]).next());
        assert_eq!(borrowed, Some(Err(error.clone())));
        let owned = block_on(runner.check_batch([pair]).next());
        assert_eq!(owned, borrowed);
    }
}

#[test]
fn execution_rechecks_the_value_after_preflight() {
    let runner = runner(budget(0));
    let mut item = Input::from(Message::new(1));
    runner.check(&item).unwrap();
    assert_eq!(block_on(runner.check_batch([&item]).next()), Some(Ok(())));
    item.vars = private();
    runner.check(&item.message).unwrap();
    let error = runner.check(&item).unwrap_err();
    rejected(&error);
    assert_eq!(block_on(runner.run(item)).unwrap_err(), error);
}

#[derive(Default)]
struct Errors(Mutex<Vec<Option<usize>>>);

impl Observer for Errors {
    fn on_start(&self, call: Call<'_>) {
        assert_eq!(call.item, Some(1));
    }

    fn on_error(&self, item: Option<usize>, error: &Error) {
        rejected(error);
        self.0.lock().unwrap().push(item);
    }
}

#[test]
fn admission_precedes_run_controls_and_records_no_steps() {
    let mut limits = budget(0);
    limits.run.max_steps = 0;
    limits.run.max_concurrency = 1;
    let runner = runner(limits);
    let wide = Options::new().with_concurrency(2.try_into().unwrap());
    let error = block_on(runner.run_with(input(private()), wide)).unwrap_err();
    assert!(error.message().contains("concurrency"));

    let token = Cancellation::new();
    token.cancel();
    let errors = Arc::new(Errors::default());
    for control in [
        Options::new(),
        Options::new().with_cancellation(token),
        Options::new().with_deadline(Instant::now()),
    ] {
        let options = control.with_observer(errors.clone());
        let failure = block_on(runner.explain(input(private()), options)).unwrap_err();
        assert_eq!(failure.steps, []);
        rejected(&failure.error);
    }
    assert_eq!(*errors.0.lock().unwrap(), [None; 3]);
}

#[test]
fn preflight_is_lazy_and_batch_rejections_are_local() {
    let runner = runner(budget(7));
    let items = || {
        [
            input(private()),
            input(Vars::from(BTreeMap::from([("k".into(), json!(1))]))),
            input(private()),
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
    rejected(&error);
    assert_eq!(pulled.get(), 1);
    assert_eq!(block_on(checks.next()), Some(Ok(())));
    drop(checks);
    assert_eq!(pulled.get(), 2);

    let errors = Arc::new(Errors::default());
    let options = Options::new()
        .with_observer(errors.clone())
        .with_concurrency(2.try_into().unwrap());
    let mut results = runner.batch(items(), options).unwrap();
    assert_eq!(block_on(results.next()), Some(Err(error.clone())));
    let output = block_on(results.next()).unwrap().unwrap();
    assert_eq!(output.stats().steps, 1);
    assert_eq!(block_on(results.next()), Some(Err(error)));
    assert_eq!(block_on(results.next()), None);
    assert_eq!(*errors.0.lock().unwrap(), [Some(0), Some(2)]);
}
