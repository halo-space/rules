use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use rules::{Compiler, Engine, Error, Fact, Limits, error::Code};
use serde_json::{Value, json};

fn rules(condition: &str) -> Value {
    json!({
        "schemaVersion":"1.0", "id":"orders", "metadata":{"title":"价格\"\n"},
        "rules":[{
            "id":"check", "when":[{"type":"order","as":"o","where":condition}],
            "then":[{"type":"assign","target":"o.valid","value":"true"}]
        }]
    })
}

#[test]
fn values_and_text_share_validation_and_execution() -> Result<(), Error> {
    let definition = rules("o.price >= 1.25");
    let fact = Fact::new("order", "1", json!({"price":1.25}));
    let expected = Engine::build(definition.to_string())?.execute(fact.clone())?;
    assert_eq!(expected.facts[0].data["valid"], true);
    assert_eq!(Engine::build(definition)?.execute(fact)?, expected);
    for invalid in [rules("other.price > 1"), rules("o."), json!({"id":"empty"})] {
        let text = Engine::build(invalid.to_string()).unwrap_err();
        assert_eq!(Engine::build(invalid).unwrap_err(), text);
    }
    Ok(())
}

#[test]
fn value_validation_matches_owned_compilation() {
    let valid = rules("o.price >= 1.25");
    assert!(Compiler::new().validate(valid.to_string()).is_ok());
    assert!(Compiler::new().validate(valid).is_ok());

    let invalid = rules("other.price > 1");
    assert_eq!(
        Compiler::new().validate(invalid.clone()).unwrap_err(),
        Engine::build(invalid).unwrap_err()
    );

    let mut limited = Limits::default();
    limited.compile.max_rule_bytes = 1;
    assert_eq!(
        Compiler::with_limits(limited)
            .validate(rules("true"))
            .unwrap_err()
            .code(),
        Code::ResourceLimitExceeded
    );
}

#[test]
fn value_budget_counts_compact_bytes_before_compilation() -> Result<(), Error> {
    let mut definition = rules("true");
    definition["payloads"] = json!([{"name":"amount","expression":"rate()"}]);
    let text = definition.to_string();
    let calls = Arc::new(AtomicUsize::new(0));
    let build = |max_rule_bytes| -> Result<Compiler, Error> {
        let mut limits = Limits::default();
        limits.compile.max_rule_bytes = max_rule_bytes;
        let mut compiler = Compiler::with_limits(limits);
        let calls = calls.clone();
        compiler.register("rate", 0, move |_| {
            calls.fetch_add(1, Ordering::Relaxed);
            Ok(json!(42))
        })?;
        Ok(compiler)
    };
    let short = build(text.len() - 1)?;
    let err = short.compile(definition.clone()).unwrap_err();
    assert_eq!(err.code(), Code::ResourceLimitExceeded);
    assert_eq!(err.location(), short.compile(&text).unwrap_err().location());
    let exact = build(text.len())?;
    assert!(exact.compile(format!(" {text}")).is_err());
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    exact.compile(definition)?;
    exact.compile(text)?;
    assert_eq!(calls.load(Ordering::Relaxed), 2);
    Ok(())
}

#[test]
fn value_limits_apply_to_the_plan_and_each_execution() -> Result<(), Error> {
    let definition = rules("true");
    let mut limits = Limits::default();
    limits.compile.max_rules = 0;
    let text = Compiler::with_limits(limits)
        .compile(definition.to_string())
        .unwrap_err();
    assert_eq!(
        Compiler::with_limits(limits)
            .compile(definition.clone())
            .unwrap_err(),
        text
    );
    let mut limits = Limits::default();
    limits.run.max_facts = 0;
    let engine = Compiler::with_limits(limits).compile(definition)?;
    let error = engine
        .execute(Fact::new("order", "1", json!({})))
        .unwrap_err();
    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    Ok(())
}

#[test]
fn nested_values_respect_the_text_parser_boundary() {
    let nested = |count| (0..count).fold(Value::Null, |child, _| Value::Array(vec![child]));
    for count in [127, 128] {
        let value = nested(count);
        let decoded = rules::json::decode(value.to_string(), usize::MAX);
        let normalized = rules::json::decode(value, usize::MAX);
        assert_eq!(decoded.is_ok(), count == 127);
        assert_eq!(normalized.is_ok(), decoded.is_ok());
    }
    let error = Engine::build(nested(20_000)).expect_err("reject before recursive serialization");
    assert_eq!(error.code(), Code::InvalidJson);
    assert_eq!(error.path(), Some("$"));
}

#[test]
fn only_text_can_detect_duplicate_keys() {
    let text = r#"{"id":"old","\u0069d":"new","schemaVersion":"1.0","rules":[]}"#;
    assert_eq!(Engine::build(text).unwrap_err().code(), Code::InvalidSchema);
    let value: Value = serde_json::from_str(text).expect("duplicate already replaced");
    assert!(Engine::build(value).is_ok());
}
