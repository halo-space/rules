use rules::{Error, Fact, Limits, error::Code};
use serde_json::{Value, json};

use super::Calls;

fn definition(condition: &str) -> Value {
    json!({"schemaVersion":"1.0","id":"fields","rules":[{
        "id":"check","vars":[
            {"name":"first","expression":"o.detail.value"},
            {"name":"second","expression":"o.detail.value"},
            {"name":"alias","expression":"second"},
            {"name":"left","expression":"watch(first)"},
            {"name":"right","expression":"watch(second)"},
            {"name":"again","expression":"watch(second)"}
        ],
        "when":[{"type":"order","as":"o","where":condition}],"then":[]
    }]})
}

fn order(id: &str, value: &Value) -> Fact {
    Fact::new("order", id, json!({"detail":{"value":value}}))
}

#[test]
fn only_demanded_fields_and_calls_run_in_candidate_order() -> Result<(), Error> {
    let calls = Calls::default();
    let mut limits = Limits::default();
    limits.run.max_calls = 8;
    let engine = calls.compiler(&limits)?.compile(definition(
        "o.id == 'skip' || (exists(alias) && right == alias && watch(o.id) == o.id && left == second && again == right)",
    ))?;
    let facts = vec![
        order("a", &json!("A")),
        Fact::new("order", "skip", json!({"detail":false})),
        order("b", &Value::Null),
    ];
    let result = engine.execute(facts)?;
    assert_eq!(result.stats.hits, 3);
    assert_eq!(
        calls.take(),
        [
            json!("A"),
            json!("a"),
            json!("A"),
            json!("A"),
            Value::Null,
            json!("b"),
            Value::Null,
            Value::Null
        ]
    );
    Ok(())
}

#[test]
fn first_reached_source_keeps_its_own_path_and_limit() -> Result<(), Error> {
    let calls = Calls::default();
    for (condition, index) in [("exists(left)", 0), ("exists(right)", 1)] {
        let mut limits = Limits::default();
        limits.run.max_value_bytes = 6;
        let engine = calls.compiler(&limits)?.compile(definition(condition))?;
        for (fact, code) in [
            (order("size", &json!("12345")), Code::ResourceLimitExceeded),
            (
                Fact::new("order", "shape", json!({"detail":false})),
                Code::ExpressionEvaluation,
            ),
        ] {
            let error = engine.execute(fact).expect_err("invalid field");
            let path = format!("rules[0].vars[{index}].expression");
            assert_eq!(error.code(), code);
            assert_eq!(error.path(), Some(path.as_str()));
            if code == Code::ResourceLimitExceeded {
                assert_eq!(error.location().unwrap().path(), "value bytes");
            }
            assert_eq!(calls.take(), Vec::<Value>::new());
        }
        assert_eq!(engine.execute(order("ok", &json!("1234")))?.stats.hits, 1);
        assert_eq!(calls.take(), [json!("1234")]);
    }
    Ok(())
}

#[test]
fn assignments_refresh_fields_and_keep_prior_outputs_owned() -> Result<(), Error> {
    let calls = Calls::default();
    let mut rule = definition("first == second");
    rule["rules"][0]["then"] = json!([
        {"type":"event","event":"before","payload":{"a":"{{left}}","b":"{{second}}"}},
        {"type":"assign","target":"o.detail.value","value":"watch('after')"},
        {"type":"invoke","name":"save","args":{"a":"{{alias}}","b":"{{right}}"}}
    ]);
    let engine = calls.compiler(&Limits::default())?.compile(rule)?;
    let result = engine.execute(order("a", &json!("before")))?;
    assert_eq!(result.events[0].payload, json!({"a":"before","b":"before"}));
    assert_eq!(result.commands[0].args, json!({"a":"after","b":"after"}));
    assert_eq!(
        calls.take(),
        [json!("before"), json!("after"), json!("after")]
    );
    Ok(())
}
