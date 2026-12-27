use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rules::{
    Compiler, Engine, Error, Fact, Limits,
    error::{Code, Phase},
    observer::{Collector, Event},
};
use serde_json::{Value, json};

use super::rule;

fn arrays(n: usize, value: Value) -> Value {
    (0..n).fold(value, |child, _| Value::Array(vec![child]))
}

fn item(depth: usize) -> Fact {
    let mut data = json!({});
    data["x"] = arrays(depth, Value::Null);
    Fact::new("item", "a", data)
}

fn definition(action: Value) -> Value {
    let mut input = rule("true");
    input["rules"][0]["then"] = Value::Array(vec![action]);
    input
}

fn check(error: &Error, path: &str) {
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    assert_eq!(error.rule_id(), Some("check"));
    assert_eq!(error.path(), Some(path));
    let location = error.location().expect("limit");
    assert_eq!(location.phase(), Phase::Limit);
    assert_eq!(location.path(), "template depth");
    assert!(error.message().contains("maximum 127, attempted 128"));
    let info = error.info();
    let wire = serde_json::to_string(&info).unwrap();
    assert_eq!(
        serde_json::from_str::<rules::error::Info>(&wire).unwrap(),
        info
    );
}

#[test]
fn each_business_object_counts_its_root_once() {
    for (field, mut action) in [
        ("payload", json!({"type":"event","event":"ok"})),
        ("args", json!({"type":"invoke","name":"save"})),
    ] {
        action[field] = json!({"unit.price":arrays(63, json!("{{i.x}}"))});
        let input = definition(action);
        let path = format!(
            r#"rules[0].then[0].{field}["unit.price"]{}"#,
            "[0]".repeat(63)
        );
        for engine in [
            Engine::build(input.to_string()).unwrap(),
            Engine::build(input).unwrap(),
        ] {
            let mut batch = engine.batch([item(64), item(63)]);
            let error = batch.next().unwrap().unwrap_err();
            check(&error, &path);
            assert_eq!(*engine.explain(item(64)).unwrap_err().error, error);
            let output = batch.next().unwrap().unwrap();
            let object = if field == "payload" {
                &output.events[0].payload
            } else {
                &output.commands[0].args
            };
            let wire = serde_json::to_string(object).unwrap();
            assert_eq!(serde_json::from_str::<Value>(&wire).unwrap(), *object);
        }
    }
}

#[test]
fn constructed_arrays_count_their_own_depth_before_copying() {
    let mut limits = Limits::default();
    limits.run.max_value_depth = usize::MAX;
    let engine = Compiler::with_limits(limits)
        .compile(definition(
            json!({"type":"event","event":"ok","payload":{"a":["{{[i.x]}}"]}}),
        ))
        .unwrap();
    engine.execute(item(124)).unwrap();
    let error = engine.execute(item(125)).unwrap_err();
    check(&error, "rules[0].then[0].payload.a[0]");
}

#[test]
fn object_parents_count_even_with_a_relaxed_value_limit() {
    let mut limits = Limits::default();
    limits.run.max_value_depth = usize::MAX;
    let engine = Compiler::with_limits(limits)
        .compile(definition(
            json!({"type":"event","event":"ok","payload":{"a":{"b":"{{i.x}}"}}}),
        ))
        .unwrap();
    engine.execute(item(125)).unwrap();
    let error = engine.execute(item(126)).unwrap_err();
    check(&error, "rules[0].then[0].payload.a.b");
}

#[test]
fn interpolation_adds_no_containers_and_value_limits_still_apply() {
    let action =
        json!({"type":"invoke","name":"save","args":{"x":arrays(63,json!("data={{i.x}}"))}});
    let engine = Engine::build(definition(action)).unwrap();
    let output = engine.execute(item(64)).unwrap();
    let field = &output.commands[0].args["x"];
    let text = field.pointer(&"/0".repeat(63)).unwrap();
    assert_eq!(text, &format!("data={}", arrays(64, Value::Null)));
    let error = engine.execute(item(65)).unwrap_err();
    assert_eq!(error.location().unwrap().path(), "value depth");
}

#[test]
fn depth_failure_skips_remaining_fields_and_actions() {
    let mut input = rule("true");
    input["rules"][0]["then"] = json!([
        {"type":"event","event":"ok","payload":{"a":arrays(63,json!("{{i.x}}")),"b":"{{touch()}}"}},
        {"type":"invoke","name":"save","args":{"c":"{{touch()}}"}}
    ]);
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let mut compiler = Compiler::new();
    compiler
        .register("touch", 0, move |_| {
            seen.fetch_add(1, Ordering::Relaxed);
            Ok(Value::Null)
        })
        .unwrap();
    let engine = compiler.compile(input).unwrap();
    let mut trace = Collector::new();
    let error = engine
        .execute_with_observer(item(64), &mut trace)
        .unwrap_err();
    check(
        &error,
        &format!("rules[0].then[0].payload.a{}", "[0]".repeat(63)),
    );
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    assert!(matches!(
        trace.events(),
        [Event::Start { .. }, Event::Hit { .. }, Event::Error { .. }]
    ));
    engine.execute(item(0)).unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), 2);
}

#[test]
fn quota_and_value_checks_precede_depth_which_precedes_output_bytes() {
    let input = definition(json!({"type":"event","event":"ok","payload":{
        "field":arrays(63, json!("{{i.x}}"))
    }}))
    .to_string();
    let mut limits = Limits::default();
    limits.run.max_decision_bytes = 512;
    let location = |limits: Limits, depth| {
        let engine = Compiler::with_limits(limits).compile(&input).unwrap();
        let mut fact = item(0);
        fact.data["x"] = arrays(depth, json!("x".repeat(1024)));
        let error = engine.execute(fact).unwrap_err();
        error.location().unwrap().path().to_owned()
    };
    assert_eq!(location(limits, 63), "decision bytes");
    assert_eq!(location(limits, 64), "template depth");
    assert_eq!(location(limits, 65), "value depth");
    limits.run.max_events = 0;
    assert_eq!(location(limits, 65), "events");
}
