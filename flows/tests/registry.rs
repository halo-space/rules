use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flows::{
    Completion, Emit, Error, Message, Outcome, Registry, Route, Runner, Vars, decision,
    error::Code,
    flow::{BoxFuture, Node},
};
use serde_json::{Value, json};

fn finish<'a>(_: &'a Node<'a>, message: Message) -> BoxFuture<'a> {
    Box::pin(async move { Ok(Outcome::Complete(message)) })
}

fn compile(registry: &Registry, config: &Value) -> Result<Runner, Error> {
    Runner::build(
        json!({
            "id": "one", "entry": "first", "strict": true,
            "nodes": [{"id": "first", "kind": "task", "config": config}]
        })
        .to_string(),
        registry,
    )
}

#[test]
fn registration_preserves_the_first_binding() -> Result<(), Error> {
    let mut registry = Registry::new();
    for kind in ["", " task"] {
        let error = registry.bind(kind, [], finish).expect_err("invalid kind");
        assert_eq!(error.code(), Code::InvalidDefinition);
    }
    let error = registry
        .bind("task", ["next "], finish)
        .expect_err("invalid route");
    assert_eq!(error.code(), Code::InvalidDefinition);

    registry.bind("task", [], finish)?;
    let error = registry
        .register("task", decision::Factory::default())
        .expect_err("duplicate kind");
    assert_eq!(error.code(), Code::DuplicateComponent);
    let runner = compile(&registry, &json!({}))?;
    drop(registry);
    let message = Message::new(json!("original"));
    let output = pollster::block_on(runner.run(message.clone()))?;
    assert_eq!(output.completions()[0].message(), &message);

    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    let error = registry
        .bind(decision::KIND, [], finish)
        .expect_err("duplicate kind");
    assert_eq!(error.code(), Code::DuplicateComponent);
    Ok(())
}

#[test]
fn functions_reject_unused_config() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("task", [], finish)?;
    compile(&registry, &Value::Null)?;
    compile(&registry, &json!({}))?;
    for config in [
        json!({"id":1}),
        json!([]),
        json!(false),
        json!(""),
        json!(0),
    ] {
        let error = compile(&registry, &config).expect_err("config requires a factory");
        assert_eq!(error.code(), Code::InvalidConfiguration);
        assert_eq!(error.node(), Some("first"));
        assert_eq!(error.step(), None);
    }
    Ok(())
}

#[test]
fn functions_obey_route_contracts() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("task", ["next", "next"], finish)?;
    let error = compile(&registry, &Value::Null).expect_err("duplicate route");
    assert_eq!(error.code(), Code::InvalidConfiguration);

    let mut registry = Registry::new();
    registry.bind("task", ["next"], finish)?;
    let error = compile(&registry, &Value::Null).expect_err("missing edge in strict mode");
    assert_eq!(error.code(), Code::InvalidDefinition);

    let mut registry = Registry::new();
    registry.bind("task", [], |_, message| {
        Box::pin(async move {
            Ok(Outcome::Emit(vec![Emit::new(
                Route::new("other")?,
                message,
            )]))
        })
    })?;
    let runner = compile(&registry, &Value::Null)?;
    let error =
        pollster::block_on(runner.run(Message::new(Value::Null))).expect_err("undeclared emission");
    assert_eq!(error.code(), Code::UnsupportedRoute);
    assert_eq!(error.node(), Some("first"));
    assert_eq!(error.step(), Some(1));
    Ok(())
}

#[test]
fn captured_state_is_shared_and_context_is_per_run() -> Result<(), Error> {
    let mut registry = Registry::new();
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&calls);
    registry.bind("forward", ["next"], move |_, message| {
        let counter = Arc::clone(&counter);
        Box::pin(async move {
            counter.fetch_add(1, Ordering::Relaxed);
            Ok(Outcome::Emit(vec![Emit::new(Route::new("next")?, message)]))
        })
    })?;
    registry.bind("check", [], |ctx, message| {
        Box::pin(async move {
            std::future::ready(()).await;
            ctx.check()?;
            assert_eq!(ctx.step(), 2);
            assert_eq!(ctx.id(), "end");
            if ctx.vars().get("tenant") != Some(message.payload()) {
                return Err(Error::new(Code::InvalidMessage, "tenant mismatch"));
            }
            Ok(Outcome::Complete(message))
        })
    })?;
    let runner = Runner::build(
        r#"{
            "id":"chain", "entry":"start", "strict":true,
            "nodes":[{"id":"start","kind":"forward"},{"id":"end","kind":"check"}],
            "edges":[{"from":"start","route":"next","to":"end"}]
        }"#,
        &registry,
    )?;
    let context = Vars::from(BTreeMap::from([("tenant".to_owned(), json!("a"))]));
    let output = pollster::block_on(runner.run((context, Message::new("a"))))?;
    assert!(matches!(
        output.completions(),
        [Completion::Complete { .. }]
    ));
    let error = pollster::block_on(runner.run(Message::new("a"))).expect_err("missing tenant");
    assert_eq!(error.code(), Code::InvalidMessage);
    assert_eq!(error.node(), Some("end"));
    assert_eq!(error.step(), Some(2));
    assert_eq!(calls.load(Ordering::Relaxed), 2);
    Ok(())
}
