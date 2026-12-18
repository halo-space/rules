use rules::{Compiler, Decision, Engine, Fact, Limits, error::Code};
use serde_json::json;

fn item() -> Fact {
    Fact::new("order", "a", json!({}))
}

#[test]
fn same_name_events_preserve_their_rule_and_count_toward_the_output_limit()
-> Result<(), Box<dyn std::error::Error>> {
    let source = json!({"schemaVersion":"1.0","id":"events","rules":(["low","high"].map(|id| json!({
        "id":id, "when":[{"type":"order","as":"o"}],
        "then":[{"type":"event","event":"notify","payload":{"a":1}}]
    })))});
    let decision = Engine::from_value(source.clone())?.execute(item())?;
    let value = serde_json::to_value(&decision)?;
    assert_eq!(
        value["events"],
        json!([
            {"ruleId":"low","name":"notify","payload":{"a":1}},
            {"ruleId":"high","name":"notify","payload":{"a":1}}
        ])
    );
    assert_eq!(serde_json::from_value::<Decision>(value)?, decision);
    let bytes = serde_json::to_vec(&decision)?.len();
    let run = |max_decision_bytes| {
        Engine::from_value_with_limits(
            source.clone(),
            Limits {
                max_decision_bytes,
                ..Limits::default()
            },
        )?
        .execute(item())
    };
    assert_eq!(run(bytes)?, decision);
    assert_eq!(
        run(bytes - 1).expect_err("one byte short").code(),
        &Code::ResourceLimitExceeded
    );
    Ok(())
}

#[test]
fn event_source_is_reserved_before_running_the_template() -> Result<(), rules::Error> {
    let id = "x".repeat(200);
    let mut compiler = Compiler::with_limits(Limits {
        max_decision_bytes: 400,
        ..Limits::default()
    });
    compiler.register("later", 0, |_| {
        panic!("ruleId must exhaust the remaining budget before rendering")
    })?;
    let engine = compiler.compile_value(json!({"schemaVersion":"1.0","id":"events","rules":[{
        "id":id,"when":[{"type":"order","as":"o"}],
        "then":[{"type":"event","event":"notify","payload":{"value":"{{later()}}"}}]
    }]}))?;
    let error = engine
        .execute(item())
        .expect_err("event envelope too large");
    assert_eq!(error.code(), &Code::ResourceLimitExceeded);
    assert_eq!(error.path(), Some("rules[0].then[0]"));
    Ok(())
}
