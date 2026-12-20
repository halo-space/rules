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
    let expected = Engine::from_json(definition.to_string())?.execute(fact.clone())?;
    assert_eq!(expected.facts[0].data["valid"], true);
    assert_eq!(Engine::from_value(definition)?.execute(fact)?, expected);
    for invalid in [rules("other.price > 1"), rules("o."), json!({"id":"empty"})] {
        let text = Engine::from_json(invalid.to_string()).unwrap_err();
        assert_eq!(Engine::from_value(invalid).unwrap_err(), text);
    }
    Ok(())
}

#[test]
fn value_validation_matches_owned_compilation() {
    let valid = rules("o.price >= 1.25");
    assert!(Engine::validate_value(valid.clone()).is_ok());
    assert!(Compiler::new().validate_value(valid).is_ok());

    let invalid = rules("other.price > 1");
    assert_eq!(
        Engine::validate_value(invalid.clone()).unwrap_err(),
        Engine::from_value(invalid).unwrap_err()
    );

    let limited = Limits {
        max_rule_bytes: 1,
        ..Limits::default()
    };
    assert_eq!(
        Compiler::with_limits(limited)
            .validate_value(rules("true"))
            .unwrap_err()
            .code(),
        &Code::ResourceLimitExceeded
    );
}

#[test]
fn value_budget_counts_compact_bytes_before_compilation() -> Result<(), Error> {
    let mut definition = rules("true");
    definition["payloads"] = json!([{"name":"amount","expression":"rate()"}]);
    let text = definition.to_string();
    let calls = Arc::new(AtomicUsize::new(0));
    let build = |max_rule_bytes| -> Result<Compiler, Error> {
        let mut compiler = Compiler::with_limits(Limits {
            max_rule_bytes,
            ..Limits::default()
        });
        let calls = calls.clone();
        compiler.register("rate", 0, move |_| {
            calls.fetch_add(1, Ordering::Relaxed);
            Ok(json!(42))
        })?;
        Ok(compiler)
    };
    let short = build(text.len() - 1)?;
    let err = short.compile_value(definition.clone()).unwrap_err();
    assert_eq!(err.code(), &Code::ResourceLimitExceeded);
    assert_eq!(err.location(), short.compile(&text).unwrap_err().location());
    let exact = build(text.len())?;
    assert!(exact.compile(format!(" {text}")).is_err());
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    exact.compile_value(definition)?;
    exact.compile(text)?;
    assert_eq!(calls.load(Ordering::Relaxed), 2);
    Ok(())
}

#[test]
fn value_limits_apply_to_the_plan_and_each_execution() -> Result<(), Error> {
    let definition = rules("true");
    let limits = Limits {
        max_rules: 0,
        ..Limits::default()
    };
    let text = Engine::from_json_with_limits(definition.to_string(), limits).unwrap_err();
    assert_eq!(
        Engine::from_value_with_limits(definition.clone(), limits).unwrap_err(),
        text
    );
    let limits = Limits {
        max_facts: 0,
        ..Limits::default()
    };
    let engine = Engine::from_value_with_limits(definition, limits)?;
    let error = engine
        .execute(Fact::new("order", "1", json!({})))
        .unwrap_err();
    assert_eq!(error.code(), &Code::ResourceLimitExceeded);
    Ok(())
}

#[test]
fn nested_values_respect_the_text_parser_boundary() {
    let nested = |count| (0..count).fold(Value::Null, |child, _| Value::Array(vec![child]));
    for count in [127, 128] {
        let value = nested(count);
        let decoded = rules::json::parse(&value.to_string());
        let normalized = rules::json::normalize(value, usize::MAX);
        assert_eq!(decoded.is_ok(), count == 127);
        assert_eq!(normalized.is_ok(), decoded.is_ok());
    }
    let error =
        Engine::from_value(nested(20_000)).expect_err("reject before recursive serialization");
    assert_eq!(error.code(), &Code::InvalidJson);
    assert_eq!(error.path(), Some("$"));
}

#[test]
fn only_text_can_detect_duplicate_keys() {
    let text = r#"{"id":"old","\u0069d":"new","schemaVersion":"1.0","rules":[]}"#;
    assert_eq!(
        Engine::from_json(text).unwrap_err().code(),
        &Code::InvalidSchema
    );
    let value = serde_json::from_str(text).expect("duplicate already replaced");
    assert!(Engine::from_value(value).is_ok());
}
