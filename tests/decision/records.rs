use rules::{Decision, Engine, Fact};
use serde_json::{Value, json};

fn result() -> Value {
    let engine = Engine::build(json!({
        "schemaVersion":"1.0","id":"orders","policy":"all",
        "rules":[{
            "id":"pay","when":[{"type":"order","as":"o"}],
            "then":[
                {"type":"assign","target":"o.paid","value":"true"},
                {"type":"event","event":"paid"},
                {"type":"invoke","name":"save"}
            ]
        }]
    }))
    .unwrap();
    let decision = engine
        .execute(vec![
            Fact::new("order", "a", json!({})),
            Fact::new("order", "b", json!({})),
        ])
        .unwrap();
    serde_json::to_value(decision).unwrap()
}

fn check_path(input: &Value, expected: &str) {
    let text = input.to_string();
    let mut reader = serde_json::Deserializer::from_str(&text);
    let error = serde_path_to_error::deserialize::<_, Decision>(&mut reader).unwrap_err();
    assert_eq!(error.path().to_string(), expected, "{error}");
    assert_eq!(error.inner().line(), 1);
    // A top-level sequence is rejected before serde_json consumes its first byte.
    if expected != "." {
        assert!(error.inner().column() > 0, "{error}");
    }
    for error in [
        serde_path_to_error::deserialize::<_, Decision>(input).unwrap_err(),
        serde_path_to_error::deserialize::<_, Decision>(input.clone()).unwrap_err(),
    ] {
        assert_eq!(error.path().to_string(), expected, "{error}");
    }
}

#[test]
fn records_require_objects_with_known_fields() {
    let valid = result();
    for (pointer, path, positional) in [
        (
            "",
            ".",
            json!(["d", null, [], [], [], [], [], valid["stats"]]),
        ),
        ("/matched/1", "matched[1]", json!(["r", {}])),
        ("/events/1", "events[1]", json!(["r", "paid", {}])),
        (
            "/updates/1",
            "updates[1]",
            json!(["order", "b", "o.paid", true]),
        ),
        ("/commands/1", "commands[1]", json!(["save", {}, "r", {}])),
        (
            "/matched/1/bindings/o",
            "matched[1].bindings.o",
            json!(["order", "b"]),
        ),
        (
            "/commands/1/bindings/o",
            "commands[1].bindings.o",
            json!(["order", "b"]),
        ),
        ("/stats", "stats", json!([1, 1, 2, 2, 2, 2, 6, 2, 2, 2])),
    ] {
        let mut input = valid.clone();
        input.pointer_mut(pointer).unwrap()["amount"] = json!(42);
        let unknown = if pointer.is_empty() {
            "amount".to_owned()
        } else {
            format!("{path}.amount")
        };
        check_path(&input, &unknown);
        *input.pointer_mut(pointer).unwrap() = positional;
        check_path(&input, path);
    }
}

#[test]
fn object_roots_stop_at_the_business_boundary() {
    let mut valid = result();
    valid.as_object_mut().unwrap().remove("version");
    for value in [
        Value::Null,
        json!(false),
        json!(42),
        json!("x"),
        json!([1, 2]),
    ] {
        valid["updates"][1]["value"] = value.clone();
        for (section, field) in [("commands", "args"), ("events", "payload")] {
            let mut invalid = valid.clone();
            invalid[section][1][field] = value.clone();
            check_path(&invalid, &format!("{section}[1].{field}"));
            valid[section][1][field] = json!({"amount":value, "bindings":{"o":["order","b"]}});
        }
        let decoded: Decision = serde_json::from_value(valid.clone()).unwrap();
        assert_eq!(decoded.version, None);
        assert_eq!(decoded.updates[1].value, value);
        assert_eq!(decoded.events[1].payload, valid["events"][1]["payload"]);
        assert_eq!(decoded.commands[1].args, valid["commands"][1]["args"]);
        valid["version"] = Value::Null;
    }
}

#[test]
fn unknown_key_fails_before_reading_its_invalid_value() {
    let mut input = result();
    input["commands"][1] = json!("__bad__");
    let key = r#""\u0061mount""#;
    let bad = format!("{{\n{key}:!,\"name\":false}}");
    let text = input.to_string().replace(r#""__bad__""#, &bad);
    let mut reader = serde_json::Deserializer::from_str(&text);
    let error = serde_path_to_error::deserialize::<_, Decision>(&mut reader).unwrap_err();
    assert_eq!(error.path().to_string(), "commands[1].amount");
    let source = error.inner();
    assert!(source.to_string().contains("unknown field"), "{source}");
    assert_eq!((source.line(), source.column()), (2, key.len()));
}
