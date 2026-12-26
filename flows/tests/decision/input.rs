use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flows::{
    Error, Message, Registry, Runner, decision,
    error::{Code, Info},
    run::Options,
};
use futures_util::StreamExt;
use pollster::block_on;
use rules::{Compiler, Limits, error::Phase};
use serde_json::{Value, json};

use super::{cause, facts, runner};

fn pair(second: &Value) -> Message {
    Message::new(json!([{"type":"order","id":"a","data":{"amount":1}}, second]))
}

fn snapshot(error: &Error, path: &str) -> Info {
    assert_eq!((error.node(), error.step()), (Some("check"), Some(1)));
    assert_eq!(error.path(), Some(path), "{error}");
    let wire = serde_json::to_string(&error.info()).unwrap();
    let info: Info = serde_json::from_str(&wire).unwrap();
    assert_eq!(info, error.info());
    assert_eq!(info.path(), Some(path));
    info
}

#[test]
fn malformed_inputs_keep_the_original_field_or_element() {
    let runner = runner();
    for (input, path) in [
        (Message::new(Value::Null), "payload"),
        (Message::new(json!({})), "payload"),
        (pair(&Value::Null), "payload[1]"),
        (pair(&json!(["order", "b", {}])), "payload[1]"),
        (pair(&json!({})), "payload[1].type"),
        (pair(&json!({"type":42,"id":false})), "payload[1].type"),
        (pair(&json!({"type":"order","data":{}})), "payload[1].id"),
        (
            pair(&json!({"type":"order","id":null,"data":{}})),
            "payload[1].id",
        ),
        (pair(&json!({"type":"order","id":"b"})), "payload[1].data"),
    ] {
        let decoded: Message =
            serde_json::from_str(&serde_json::to_string(&input).unwrap()).unwrap();
        let error = block_on(runner.run(input)).unwrap_err();
        assert_eq!(error, block_on(runner.run(decoded)).unwrap_err());
        assert_eq!(error.code(), Code::InvalidMessage);
        assert!(std::error::Error::source(&error).is_none());
        assert!(snapshot(&error, path).source().is_none());
    }
}

#[test]
fn extra_keys_use_the_same_escaping_as_definition_fields() {
    let runner = runner();
    for (key, path) in [
        ("z", "payload[1].z"),
        ("true", "payload[1].true"),
        (
            "$serde_json::private::Number",
            r#"payload[1]["$serde_json::private::Number"]"#,
        ),
        ("", r#"payload[1][""]"#),
        ("0", r#"payload[1]["0"]"#),
        ("bad.key", r#"payload[1]["bad.key"]"#),
        ("a[0]\"\\\n", r#"payload[1]["a[0]\"\\\n"]"#),
    ] {
        let item = json!({"zz":true,"id":"b","type":"order","data":{},(key):"secret"});
        let error = block_on(runner.run(pair(&item))).unwrap_err();
        assert_eq!(error.code(), Code::InvalidMessage);
        assert!(!error.message().contains("secret"));
        snapshot(&error, path);
    }
}

#[test]
fn fact_errors_preserve_both_paths() {
    let runner = runner();
    for (item, field, code) in [
        (
            json!({"type":" ","id":"b","data":{}}),
            "type",
            rules::error::Code::InvalidFact,
        ),
        (
            json!({"type":"order","id":"","data":{}}),
            "id",
            rules::error::Code::InvalidFact,
        ),
        (
            json!({"type":"order","id":"a","data":{}}),
            "id",
            rules::error::Code::DuplicateFactId,
        ),
        (
            json!({"type":"order","id":"b","data":[]}),
            "data",
            rules::error::Code::InvalidFact,
        ),
    ] {
        let error = block_on(runner.run(pair(&item))).unwrap_err();
        assert_eq!(error.code(), Code::ComponentExecution);
        let info = snapshot(&error, &format!("payload[1].{field}"));
        let source = cause(&error);
        assert_eq!(source.code(), code);
        assert_eq!(source.location().unwrap().phase(), Phase::Fact);
        assert_eq!(source.path().unwrap(), format!("facts[1].{field}"));
        assert_eq!(info.source(), Some(&source.info()));
    }
}

fn build(factory: decision::Factory) -> Runner {
    let mut registry = Registry::new();
    registry.register(decision::KIND, factory).unwrap();
    Runner::build(
        json!({"id":"flow","entry":"check","nodes":[
            {"id":"check","kind":"decision","config":{"rules":{
                "id":"orders","schemaVersion":"1.0","rules":[]
            }}}
        ]}),
        &registry,
    )
    .unwrap()
}

#[test]
fn limit_names_remain_separate_from_input_locations() {
    let input = pair(&json!({"type":"order","id":"b","data":{"amount":1000}}));
    let bytes = serde_json::to_vec(input.payload()).unwrap().len();
    for (count, data, total, name, suffix) in [
        (1, 100, bytes, "facts", "[1]"),
        (2, 13, bytes, "fact bytes", "[1].data"),
        (2, 100, bytes - 1, "input bytes", "[1]"),
        (2, 100, 1, "input bytes", ""),
    ] {
        let mut limits = Limits::default();
        limits.run.max_facts = count;
        limits.run.max_fact_bytes = data;
        limits.run.max_input_bytes = total;
        let runner = build(decision::Factory::new(Compiler::with_limits(limits)));
        let error = block_on(runner.run(input.clone())).unwrap_err();
        let info = snapshot(&error, &format!("payload{suffix}"));
        let source = info.source().unwrap();
        assert_eq!(source.path().unwrap(), format!("facts{suffix}"));
        let location = source.location().unwrap();
        assert_eq!((location.phase(), location.path()), (Phase::Limit, name));
    }
}

#[test]
fn malformed_batch_item_skips_rule_work_and_preserves_the_fact_index() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let runner = build(decision::Factory::default().with_observer(move |_| {
        count.fetch_add(1, Ordering::Relaxed);
        rules::observer::Collector::new()
    }));
    let invalid = pair(&json!({"type":"order","data":{}}));
    let empty = Message::new(json!([]));
    let options = Options::new().with_concurrency(2.try_into().unwrap());
    let batch = runner.batch([invalid, empty, facts(10)], options).unwrap();
    let results = block_on(batch.collect::<Vec<_>>());
    snapshot(results[0].as_ref().unwrap_err(), "payload[1].id");
    assert!(results[1].is_ok() && results[2].is_ok());
    assert_eq!(calls.load(Ordering::Relaxed), 2);
}

#[test]
fn a_later_positional_record_precedes_admission_and_observation() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let runner = build(decision::Factory::default().with_observer(move |_| {
        count.fetch_add(1, Ordering::Relaxed);
        rules::observer::Collector::new()
    }));
    let first = json!({"type":"order","id":"a","data":null});
    let input = Message::new(json!([first, ["order", "b", {}]]));
    let error = block_on(runner.run(input)).unwrap_err();
    assert_eq!(error.code(), Code::InvalidMessage);
    assert!(snapshot(&error, "payload[1]").source().is_none());
    assert!(std::error::Error::source(&error).is_none());
    assert_eq!(calls.load(Ordering::Relaxed), 0);

    let error = block_on(runner.run(Message::new(json!([first])))).unwrap_err();
    assert_eq!(error.code(), Code::ComponentExecution);
    let info = snapshot(&error, "payload[0].data");
    let original = cause(&error);
    assert_eq!(original.code(), rules::error::Code::InvalidFact);
    assert_eq!(original.path(), Some("facts[0].data"));
    assert_eq!(info.source(), Some(&original.info()));
    assert_eq!(calls.load(Ordering::Relaxed), 1);
}
