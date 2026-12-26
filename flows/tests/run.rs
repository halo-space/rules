use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use flows::{
    Completion, Component, Emit, Error, Factory, Limits, Message, Outcome, Registry, Route, Runner,
    Vars,
    error::Code,
    flow::{BoxFuture, Node},
    run::{Cancellation, Options},
};
use serde::Deserialize;
use serde_json::{Value, json};

struct Build {
    visits: Arc<Mutex<Vec<String>>>,
}

struct Step {
    name: String,
    routes: Vec<Route>,
    behavior: Behavior,
    visits: Arc<Mutex<Vec<String>>>,
}

enum Behavior {
    Emit(Route),
    Complete,
    Empty,
    Context(String),
    Grow(usize),
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum Config {
    Emit {
        name: String,
        declared: String,
        actual: String,
    },
    Complete {
        name: String,
    },
    Empty {
        name: String,
        declared: String,
    },
    Context {
        name: String,
        variable: String,
    },
    Grow {
        name: String,
        bytes: usize,
    },
}

impl Factory for Build {
    fn build(&self, config: &Value) -> Result<Arc<dyn Component>, Error> {
        let config: Config = serde_json::from_value(config.clone())
            .map_err(|error| Error::new(Code::InvalidConfiguration, error.to_string()))?;
        let (name, routes, behavior) = match config {
            Config::Emit {
                name,
                declared,
                actual,
            } => (
                name,
                vec![Route::new(declared)?],
                Behavior::Emit(Route::new(actual)?),
            ),
            Config::Complete { name } => (name, Vec::new(), Behavior::Complete),
            Config::Empty { name, declared } => {
                (name, vec![Route::new(declared)?], Behavior::Empty)
            }
            Config::Context { name, variable } => (name, Vec::new(), Behavior::Context(variable)),
            Config::Grow { name, bytes } => (name, Vec::new(), Behavior::Grow(bytes)),
        };
        Ok(Arc::new(Step {
            name,
            routes,
            behavior,
            visits: Arc::clone(&self.visits),
        }))
    }
}

impl Component for Step {
    fn routes(&self) -> &[Route] {
        &self.routes
    }

    fn execute<'a>(&'a self, context: &'a Node<'a>, message: Message) -> BoxFuture<'a> {
        Box::pin(async move {
            self.visits
                .lock()
                .expect("visit log lock should not be poisoned")
                .push(self.name.clone());
            match &self.behavior {
                Behavior::Emit(route) => Ok(Outcome::Emit(vec![Emit::new(route.clone(), message)])),
                Behavior::Complete => Ok(Outcome::Complete(message)),
                Behavior::Empty => Ok(Outcome::Emit(Vec::new())),
                Behavior::Context(variable) => {
                    let payload = context.vars().get(variable).cloned().unwrap_or(Value::Null);
                    Ok(Outcome::Complete(Message::new(payload)))
                }
                Behavior::Grow(bytes) => Ok(Outcome::Complete(Message::new(json!({
                    "value": "x".repeat(*bytes),
                })))),
            }
        })
    }
}

fn registry(visits: Arc<Mutex<Vec<String>>>) -> Registry {
    let mut registry = Registry::new();
    registry
        .register("test", Build { visits })
        .expect("registration should succeed");
    registry
}

const FAN_OUT: &str = r#"{
    "id":"fan_out",
    "entry":"a",
    "nodes":[
        {"id":"a","kind":"test","config":{"action":"emit","name":"a","declared":"next","actual":"next"}},
        {"id":"b","kind":"test","config":{"action":"complete","name":"b"}},
        {"id":"c","kind":"test","config":{"action":"complete","name":"c"}}
    ],
    "edges":[
        {"from":"a","to":"b","route":"next"},
        {"from":"a","to":"c","route":"next"}
    ]
}"#;

#[test]
fn fan_out_executes_in_edge_order() {
    let visits = Arc::new(Mutex::new(Vec::new()));
    let runner = Runner::build(FAN_OUT, &registry(Arc::clone(&visits)))
        .expect("fan-out graph should compile");
    let output =
        pollster::block_on(runner.run(Message::new(json!({"id": 1})))).expect("run should succeed");

    assert_eq!(
        *visits.lock().expect("visit log lock should be available"),
        ["a", "b", "c"]
    );
    assert_eq!(output.stats().steps, 3);
    assert_eq!(output.stats().emits, 1);
    assert_eq!(output.stats().completions, 2);
    assert_eq!(output.completions().len(), 2);
    assert_eq!(output.completions()[0].node(), "b");
    assert_eq!(output.completions()[1].node(), "c");
}

#[test]
fn route_without_target_completes_the_branch() {
    let runner = Runner::build(
        r#"{"id":"terminal","entry":"a","nodes":[{"id":"a","kind":"test","config":{"action":"emit","name":"a","declared":"next","actual":"next"}}]}"#,
        &registry(Arc::new(Mutex::new(Vec::new()))),
    )
    .expect("terminal route graph should compile");
    let output = pollster::block_on(runner.run(Message::new(7))).expect("run should succeed");

    assert!(matches!(
        &output.completions()[0],
        Completion::Unhandled { node, route, .. }
            if node == "a" && route.as_str() == "next"
    ));
}

#[test]
fn one_step_can_complete_several_routes_in_order() {
    let mut registry = Registry::new();
    registry
        .bind("split", ["end"], |_, _| {
            Box::pin(async {
                let route = Route::new("end")?;
                Ok(Outcome::Emit(vec![
                    Emit::new(route.clone(), Message::new(1)),
                    Emit::new(route, Message::new(2)),
                ]))
            })
        })
        .unwrap();
    let graph = r#"{"id":"terminal","entry":"a","nodes":[{"id":"a","kind":"split"}]}"#;
    let run = |max| {
        let mut limits = Limits::default();
        limits.run.max_completions = max;
        let runner = Runner::build_with(graph, &registry, limits).unwrap();
        pollster::block_on(runner.run(Message::new(0)))
    };
    let error = run(1).unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!((error.node(), error.step()), (Some("a"), Some(1)));

    let output = run(2).unwrap();
    assert_eq!(output.stats().steps, 1);
    assert_eq!(output.stats().completions, 2);
    assert_eq!(output.completions()[0].message(), &Message::new(1));
    assert_eq!(output.completions()[1].message(), &Message::new(2));
}

#[test]
fn empty_and_undeclared_emissions_fail() {
    let cases = [
        (
            r#"{"id":"empty","entry":"a","nodes":[{"id":"a","kind":"test","config":{"action":"empty","name":"a","declared":"next"}}]}"#,
            Code::ComponentExecution,
        ),
        (
            r#"{"id":"bad","entry":"a","nodes":[{"id":"a","kind":"test","config":{"action":"emit","name":"a","declared":"next","actual":"other"}}]}"#,
            Code::UnsupportedRoute,
        ),
    ];
    for (input, expected) in cases {
        let runner = Runner::build(input, &registry(Arc::new(Mutex::new(Vec::new()))))
            .expect("graph should compile");
        let error = pollster::block_on(runner.run(Message::new(Value::Null)))
            .expect_err("invalid outcome should fail");
        assert_eq!(error.code(), expected);
        assert_eq!(error.node(), Some("a"));
        assert_eq!(error.step(), Some(1));
        assert_eq!(error.message().matches("node 'a':").count(), 1);
    }
}

#[test]
fn runs_keep_context_values_isolated() {
    let runner = Runner::build(
        r#"{"id":"context","entry":"a","nodes":[{"id":"a","kind":"test","config":{"action":"context","name":"a","variable":"tenant"}}]}"#,
        &registry(Arc::new(Mutex::new(Vec::new()))),
    )
    .expect("context graph should compile");

    let context = |tenant| Vars::from(BTreeMap::from([("tenant".to_owned(), json!(tenant))]));
    let first = pollster::block_on(runner.run((context("one"), Message::new(Value::Null))))
        .expect("first run should succeed");
    let second = pollster::block_on(runner.run((context("two"), Message::new(Value::Null))))
        .expect("second run should succeed");

    assert_eq!(first.completions()[0].message().payload(), "one");
    assert_eq!(second.completions()[0].message().payload(), "two");
}

#[test]
fn pending_and_step_limits_fail_without_output() {
    let registry = registry(Arc::new(Mutex::new(Vec::new())));
    let mut exact = Limits::default();
    exact.run.max_pending = 2;
    exact.run.max_completions = 2;
    let runner = Runner::build_with(FAN_OUT, &registry, exact)
        .expect("exact execution limits should accept the graph");
    let output = pollster::block_on(runner.run(Message::new(Value::Null)))
        .expect("exact execution limits should accept the run");
    assert_eq!(output.completions().len(), 2);

    let mut pending = Limits::default();
    pending.run.max_pending = 1;
    let runner = Runner::build_with(FAN_OUT, &registry, pending)
        .expect("plan limits should not reject the graph");
    let error = pollster::block_on(runner.run(Message::new(Value::Null)))
        .expect_err("fan-out should exceed pending limit");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.node(), Some("a"));
    assert_eq!(error.step(), Some(1));

    let mut initial_pending = Limits::default();
    initial_pending.run.max_pending = 0;
    let runner = Runner::build_with(FAN_OUT, &registry, initial_pending)
        .expect("initial pending limit belongs to execution");
    let error = pollster::block_on(runner.run(Message::new(Value::Null)))
        .expect_err("zero pending limit should fail before entry");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.node(), Some("a"));
    assert_eq!(error.step(), Some(1));

    let mut steps = Limits::default();
    steps.run.max_steps = 2;
    let runner = Runner::build_with(FAN_OUT, &registry, steps)
        .expect("plan limits should not reject the graph");
    let error = pollster::block_on(runner.run(Message::new(Value::Null)))
        .expect_err("third step should exceed limit");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.node(), Some("c"));
    assert_eq!(error.step(), Some(3));

    let mut initial_steps = Limits::default();
    initial_steps.run.max_steps = 0;
    let runner = Runner::build_with(FAN_OUT, &registry, initial_steps)
        .expect("initial step limit belongs to execution");
    let error = pollster::block_on(runner.run(Message::new(Value::Null)))
        .expect_err("zero step limit should fail before entry");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.node(), Some("a"));
    assert_eq!(error.step(), Some(1));

    let mut completions = Limits::default();
    completions.run.max_completions = 1;
    let runner = Runner::build_with(FAN_OUT, &registry, completions)
        .expect("completion limit should not reject the graph");
    let error = pollster::block_on(runner.run(Message::new(Value::Null)))
        .expect_err("second completion should exceed limit");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);

    let mut explicit = Limits::default();
    explicit.run.max_completions = 0;
    let runner = Runner::build_with(
        r#"{"id":"explicit","entry":"a","nodes":[{"id":"a","kind":"test","config":{"action":"complete","name":"a"}}]}"#,
        &registry,
        explicit,
    )
    .expect("explicit completion limit belongs to execution");
    let error = pollster::block_on(runner.run(Message::new(Value::Null)))
        .expect_err("explicit completion should exceed zero limit");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.node(), Some("a"));
    assert_eq!(error.step(), Some(1));
}

#[test]
fn message_limit_rejects_oversized_input_before_component() {
    let visits = Arc::new(Mutex::new(Vec::new()));
    let mut limits = Limits::default();
    limits.run.max_message_bytes = 32;
    let runner = Runner::build_with(FAN_OUT, &registry(Arc::clone(&visits)), limits)
        .expect("plan should compile");
    let error = pollster::block_on(runner.run(Message::new(json!({
        "value": "this message is too large",
    }))))
    .expect_err("oversized entry message should fail");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.node(), Some("a"));
    assert_eq!(error.step(), Some(1));
    assert!(
        visits
            .lock()
            .expect("visit log lock should be available")
            .is_empty()
    );
}

#[test]
fn runner_check_accepts_input_and_exposes_limits_without_calling_component() {
    let visits = Arc::new(Mutex::new(Vec::new()));
    let mut limits = Limits::default();
    limits.run.max_pending = 1;
    let runner = Runner::build_with(FAN_OUT, &registry(Arc::clone(&visits)), limits)
        .expect("plan should compile");

    assert_eq!(runner.limits(), limits.run);
    runner
        .check(&Message::new(json!({"id": 1})))
        .expect("valid message should pass preflight");
    assert!(
        visits
            .lock()
            .expect("visit log lock should be available")
            .is_empty()
    );
}

#[test]
fn runner_check_rejects_initial_pending_and_message_size_with_context() {
    let mut pending = Limits::default();
    pending.run.max_pending = 0;
    let pending_plan = Runner::build_with(
        FAN_OUT,
        &registry(Arc::new(Mutex::new(Vec::new()))),
        pending,
    )
    .expect("plan should compile");
    let pending_error = pending_plan
        .check(&Message::new(Value::Null))
        .expect_err("zero pending limit should fail preflight");
    assert_eq!(pending_error.code(), Code::ResourceLimitExceeded);
    assert_eq!(pending_error.node(), Some("a"));
    assert_eq!(pending_error.step(), Some(1));

    let mut message_limits = Limits::default();
    message_limits.run.max_message_bytes = 16;
    let message_plan = Runner::build_with(
        FAN_OUT,
        &registry(Arc::new(Mutex::new(Vec::new()))),
        message_limits,
    )
    .expect("plan should compile");
    let message_error = message_plan
        .check(&Message::new(json!({"value": "message is too large"})))
        .expect_err("oversized message should fail preflight");
    assert_eq!(message_error.code(), Code::ResourceLimitExceeded);
    assert_eq!(message_error.node(), Some("a"));
    assert_eq!(message_error.step(), Some(1));
}

#[test]
fn message_limit_rejects_component_growth() {
    let registry = registry(Arc::new(Mutex::new(Vec::new())));
    let mut limits = Limits::default();
    limits.run.max_message_bytes = 64;
    let runner = Runner::build_with(
        r#"{
            "id":"grow",
            "entry":"a",
            "nodes":[{"id":"a","kind":"test","config":{"action":"grow","name":"a","bytes":128}}]
        }"#,
        &registry,
        limits,
    )
    .expect("plan should compile");
    let error = pollster::block_on(runner.run(Message::new(Value::Null)))
        .expect_err("oversized component output should fail");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.node(), Some("a"));
    assert_eq!(error.step(), Some(1));
}

#[test]
fn message_limit_accepts_the_exact_serialized_boundary() {
    let message = Message::new(json!({"value": "x"}));
    let bytes = serde_json::to_vec(&message)
        .expect("message should serialize")
        .len();
    let mut limits = Limits::default();
    limits.run.max_message_bytes = bytes;
    let runner = Runner::build_with(
        r#"{
            "id":"exact_message",
            "entry":"a",
            "nodes":[{"id":"a","kind":"test","config":{"action":"complete","name":"a"}}]
        }"#,
        &registry(Arc::new(Mutex::new(Vec::new()))),
        limits,
    )
    .expect("plan should compile");

    let output =
        pollster::block_on(runner.run(message)).expect("exact message boundary should pass");
    assert_eq!(output.completions().len(), 1);
}

#[test]
fn message_limit_includes_metadata() {
    let payload = Message::new(json!({"value": "x"}));
    let payload_bytes = serde_json::to_vec(&payload)
        .expect("message should serialize")
        .len();
    let message = Message::with_metadata(
        json!({"value": "x"}),
        BTreeMap::from([("trace".to_owned(), json!("metadata that exceeds the limit"))]),
    );
    let mut limits = Limits::default();
    limits.run.max_message_bytes = payload_bytes;
    let runner = Runner::build_with(
        r#"{
            "id":"metadata_message",
            "entry":"a",
            "nodes":[{"id":"a","kind":"test","config":{"action":"complete","name":"a"}}]
        }"#,
        &registry(Arc::new(Mutex::new(Vec::new()))),
        limits,
    )
    .expect("plan should compile");

    let error = pollster::block_on(runner.run(message))
        .expect_err("metadata should participate in the size limit");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
}

#[test]
fn cancelled_run_stops_before_entry() {
    let visits = Arc::new(Mutex::new(Vec::new()));
    let runner =
        Runner::build(FAN_OUT, &registry(Arc::clone(&visits))).expect("graph should compile");
    let token = Cancellation::new();
    token.cancel();

    let error = pollster::block_on(runner.run_with(
        Message::new(Value::Null),
        Options::new().with_cancellation(token),
    ))
    .expect_err("cancelled run should fail");

    assert_eq!(error.code(), Code::Cancelled);
    assert_eq!(error.node(), Some("a"));
    assert_eq!(error.step(), Some(1));
    assert!(
        visits
            .lock()
            .expect("visit log should be available")
            .is_empty()
    );
}

#[test]
fn expired_deadline_stops_before_entry() {
    let visits = Arc::new(Mutex::new(Vec::new()));
    let runner =
        Runner::build(FAN_OUT, &registry(Arc::clone(&visits))).expect("graph should compile");
    let deadline = Instant::now()
        .checked_sub(Duration::from_millis(1))
        .expect("an instant can subtract one millisecond");

    let error = pollster::block_on(runner.run_with(
        Message::new(Value::Null),
        Options::new().with_deadline(deadline),
    ))
    .expect_err("expired deadline should fail");

    assert_eq!(error.code(), Code::DeadlineExceeded);
    assert!(
        visits
            .lock()
            .expect("visit log should be available")
            .is_empty()
    );
}

#[test]
fn buffer_counts_all_copies_and_releases_dequeued_messages() {
    let message = Message::with_metadata(
        json!({"id":"a"}),
        BTreeMap::from([("trace".to_owned(), json!("trace-1"))]),
    );
    let bytes = serde_json::to_vec(&message).expect("encoded message").len();
    let visits = Arc::new(Mutex::new(Vec::new()));
    let registry = registry(Arc::clone(&visits));
    let run = |max_buffer_bytes| {
        let mut limits = Limits::default();
        limits.run.max_buffer_bytes = max_buffer_bytes;
        let runner = Runner::build_with(FAN_OUT, &registry, limits).expect("valid fan-out");
        pollster::block_on(runner.run(message.clone()))
    };

    let error = run(bytes - 1).expect_err("entry exceeds budget");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!((error.node(), error.step()), (Some("a"), Some(1)));
    assert!(visits.lock().unwrap().is_empty());

    let error = run(bytes * 2 - 1).expect_err("fan-out exceeds budget");
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!((error.node(), error.step()), (Some("a"), Some(1)));
    assert_eq!(*visits.lock().unwrap(), ["a"]);

    let output = run(bytes * 2).expect("exact combined boundary");
    assert_eq!(output.completions().len(), 2);
}

#[test]
fn completed_and_unhandled_messages_keep_their_budget() {
    let message = Message::new(json!({"value":"x".repeat(80)}));
    let bytes = serde_json::to_vec(&message).expect("encoded message").len();
    for behavior in [
        r#""action":"complete""#,
        r#""action":"emit","declared":"stop","actual":"stop""#,
    ] {
        let input = FAN_OUT
            .replace(
                r#""action":"complete","name":"b""#,
                &format!(r#"{behavior},"name":"b""#),
            )
            .replace(
                r#""action":"complete","name":"c""#,
                r#""action":"grow","name":"c","bytes":81"#,
            );
        let mut limits = Limits::default();
        limits.run.max_buffer_bytes = bytes * 2;
        let registry = registry(Arc::new(Mutex::new(Vec::new())));
        let runner = Runner::build_with(&input, &registry, limits).expect("valid graph");
        let error = pollster::block_on(runner.run(message.clone()))
            .expect_err("last completion is one byte over");
        assert_eq!(error.code(), Code::ResourceLimitExceeded);
        assert_eq!((error.node(), error.step()), (Some("c"), Some(3)));
    }
}
