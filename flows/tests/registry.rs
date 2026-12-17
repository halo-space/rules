use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flows::{
    BoxFuture, Completion, Context, Emit, Error, ErrorCode, Message, Outcome, Plan, Registry,
    Route, Runner, decision, flow,
};
use serde_json::{Value, json};

fn finish<'a>(_: &'a flow::Context<'a>, message: Message) -> BoxFuture<'a> {
    Box::pin(async move { Ok(Outcome::Complete(message)) })
}

fn plan(registry: &Registry, config: &Value) -> Result<Plan, Error> {
    Plan::from_json(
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
        assert_eq!(error.code(), ErrorCode::InvalidDefinition);
    }
    let error = registry
        .bind("task", ["next "], finish)
        .expect_err("invalid route");
    assert_eq!(error.code(), ErrorCode::InvalidDefinition);

    registry.bind("task", [], finish)?;
    let error = registry
        .register("task", decision::Factory)
        .expect_err("duplicate kind");
    assert_eq!(error.code(), ErrorCode::DuplicateComponent);
    let runner = Runner::new(plan(&registry, &json!({}))?);
    drop(registry);
    let message = Message::new(json!("original"));
    let output = pollster::block_on(runner.run(message.clone()))?;
    assert_eq!(output.completions()[0].message(), &message);

    let mut registry = Registry::new();
    decision::register(&mut registry)?;
    let error = registry
        .bind(decision::KIND, [], finish)
        .expect_err("duplicate kind");
    assert_eq!(error.code(), ErrorCode::DuplicateComponent);
    Ok(())
}

#[test]
fn functions_reject_unused_config() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("task", [], finish)?;
    plan(&registry, &Value::Null)?;
    plan(&registry, &json!({}))?;
    for config in [
        json!({"id":1}),
        json!([]),
        json!(false),
        json!(""),
        json!(0),
    ] {
        let error = plan(&registry, &config).expect_err("config requires a factory");
        assert_eq!(error.code(), ErrorCode::InvalidConfiguration);
        assert_eq!(error.node(), Some("first"));
        assert_eq!(error.step(), None);
    }
    Ok(())
}

#[test]
fn functions_obey_route_contracts() -> Result<(), Error> {
    let mut registry = Registry::new();
    registry.bind("task", ["next", "next"], finish)?;
    let error = plan(&registry, &Value::Null).expect_err("duplicate route");
    assert_eq!(error.code(), ErrorCode::InvalidConfiguration);

    let mut registry = Registry::new();
    registry.bind("task", ["next"], finish)?;
    let error = plan(&registry, &Value::Null).expect_err("missing edge in strict mode");
    assert_eq!(error.code(), ErrorCode::InvalidDefinition);

    let mut registry = Registry::new();
    registry.bind("task", [], |_, message| {
        Box::pin(async move {
            Ok(Outcome::Emit(vec![Emit::new(
                Route::new("other")?,
                message,
            )]))
        })
    })?;
    let runner = Runner::new(plan(&registry, &Value::Null)?);
    let error =
        pollster::block_on(runner.run(Message::new(Value::Null))).expect_err("undeclared emission");
    assert_eq!(error.code(), ErrorCode::UnsupportedRoute);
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
            assert_eq!(ctx.node_id(), "end");
            if ctx.get("tenant") != Some(message.payload()) {
                return Err(Error::new(ErrorCode::InvalidMessage, "tenant mismatch"));
            }
            Ok(Outcome::Complete(message))
        })
    })?;
    let runner = Runner::new(Plan::from_json(
        r#"{
            "id":"chain", "entry":"start", "strict":true,
            "nodes":[{"id":"start","kind":"forward"},{"id":"end","kind":"check"}],
            "edges":[{"from":"start","route":"next","to":"end"}]
        }"#,
        &registry,
    )?);
    let context = Context::from_variables([("tenant".to_owned(), json!("a"))].into());
    let output = pollster::block_on(runner.run_with(context, Message::new("a")))?;
    assert!(matches!(
        output.completions(),
        [Completion::Complete { .. }]
    ));
    let error = pollster::block_on(runner.run(Message::new("a"))).expect_err("missing tenant");
    assert_eq!(error.code(), ErrorCode::InvalidMessage);
    assert_eq!(error.node(), Some("end"));
    assert_eq!(error.step(), Some(2));
    assert_eq!(calls.load(Ordering::Relaxed), 2);
    Ok(())
}
