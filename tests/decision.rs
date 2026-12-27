use rules::{Decision, Engine, Fact};
use serde_json::{Value, json};

#[path = "decision/bindings.rs"]
mod bindings;
#[path = "decision/records.rs"]
mod records;

fn decision() -> Result<Decision, rules::Error> {
    let engine = Engine::build(json!({
        "schemaVersion": "1.0",
        "id": "decision_rules",
        "version": "1",
        "policy": "first",
        "rules": [{
            "id": "match_order",
            "when": [{"type": "order", "as": "o"}],
            "then": [
                {"type": "invoke", "name": "save", "args": {"id": "{{o.id}}"}},
                {"type": "invoke", "name": "notify", "args": {"id": "{{o.id}}"}}
            ]
        }]
    }))?;
    engine.execute(vec![
        Fact::new("order", "order-1", json!({})),
        Fact::new("order", "order-2", json!({})),
    ])
}

#[test]
fn commands_and_counts_round_trip() -> Result<(), Box<dyn std::error::Error>> {
    let result = decision()?;
    let value = serde_json::to_value(&result)?;
    assert_eq!(value["id"], "decision_rules");
    assert_eq!(value["version"], "1");
    assert_eq!(value["matched"].as_array().expect("matches").len(), 1);
    assert_eq!(value["updates"], json!([]));
    assert_eq!(value["facts"].as_array().expect("facts").len(), 2);
    assert_eq!(value["commands"][0]["name"], "save");
    assert_eq!(value["commands"][1]["name"], "notify");
    assert_eq!(value["commands"][1]["args"]["id"], "order-1");
    assert_eq!(value["stats"]["hits"], 2);
    assert_eq!(value["stats"]["selected"], 1);
    assert_eq!(value["stats"]["commands"], 2);
    assert!(value.get("rulesetId").is_none());
    assert!(value.get("success").is_none());
    assert_eq!(serde_json::from_value::<Decision>(value)?, result);
    Ok(())
}

#[test]
fn old_keys_cannot_replace_required_fields() -> Result<(), Box<dyn std::error::Error>> {
    let value = serde_json::to_value(decision()?)?;
    for (path, key, old) in [
        ("", "commands", "invocations"),
        ("/stats", "selected", "selectedHits"),
    ] {
        let mut input = value.clone();
        let object = input
            .pointer_mut(path)
            .and_then(Value::as_object_mut)
            .expect("output object");
        let field = object.remove(key).expect("required key");
        assert!(object.insert(old.to_owned(), field).is_none());
        let err = serde_json::from_value::<Decision>(input).expect_err("old key");
        assert!(err.to_string().contains(key), "{err}");
    }
    Ok(())
}
