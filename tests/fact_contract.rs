use rules::{Engine, Fact, error::Code};
use serde_json::json;

#[test]
fn fact_requires_identity_type_and_object_data() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "fact_rules",
      "rules": [
        {
          "id": "any_order",
          "when": [{ "type": "order", "as": "order" }],
          "then": []
        }
      ]
    }
    "#;
    let engine = Engine::build(input).expect("rule should compile");

    let error = engine
        .execute(Fact::new("order", "order-1", json!(42)))
        .expect_err("scalar fact data must fail");

    assert_eq!(error.code(), Code::InvalidFact);
}

#[test]
fn duplicate_fact_identity_is_rejected() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "fact_rules",
      "rules": [
        {
          "id": "any_order",
          "when": [{ "type": "order", "as": "order" }],
          "then": []
        }
      ]
    }
    "#;
    let engine = Engine::build(input).expect("rule should compile");

    let error = engine
        .execute(vec![
            Fact::new("order", "order-1", json!({ "amount": 1 })),
            Fact::new("order", "order-1", json!({ "amount": 2 })),
        ])
        .expect_err("duplicate fact identity must fail");

    assert_eq!(error.code(), Code::DuplicateFactId);
}

#[test]
fn fact_json_uses_canonical_type_field() {
    let fact = Fact::new("order", "order-1", json!({ "amount": 100 }));
    let value = serde_json::to_value(fact).expect("fact should serialize");

    assert_eq!(value["type"], json!("order"));
    assert!(value.get("factType").is_none());
}

#[test]
fn positional_facts_fail_at_the_record() {
    use serde::Deserialize;

    let item = json!(["order", "order-1", {}]);
    assert!(serde_json::from_str::<Fact>(&item.to_string()).is_err());
    assert!(serde_json::from_value::<Fact>(item.clone()).is_err());
    assert!(Fact::deserialize(&item).is_err());
    let pair = json!([{"type":"order","id":"ok","data":{}},item]);
    let text = pair.to_string();
    let mut reader = serde_json::Deserializer::from_str(&text);
    let text_error = serde_path_to_error::deserialize::<_, Vec<Fact>>(&mut reader)
        .expect_err("the second text record is positional");
    assert_eq!(text_error.path().to_string(), "[1]");
    let error = serde_path_to_error::deserialize::<_, Vec<Fact>>(&pair)
        .expect_err("the second record is positional");
    assert_eq!(error.path().to_string(), "[1]");
}

#[test]
fn serde_keeps_field_paths_and_rejects_duplicate_names() {
    for (text, path) in [
        (r#"[{"type":false,"id":"a","data":{}}]"#, "[0].type"),
        (r#"[{"type":"order","id":null,"data":{}}]"#, "[0].id"),
        (
            r#"[{"type":"order","id":"a","data":[{"n":1,"n":2}]}]"#,
            "[0].data[0]",
        ),
    ] {
        let mut input = serde_json::Deserializer::from_str(text);
        let error = serde_path_to_error::deserialize::<_, Vec<Fact>>(&mut input)
            .expect_err("malformed record");
        assert_eq!(error.path().to_string(), path, "{error}");
        assert!(error.inner().column() > 0);
    }
    for text in [
        r#"{"type":"a","ty\u0070e":"a","id":"b","data":{}}"#,
        r#"{"type":"a","id":"b","i\u0064":"b","data":{}}"#,
        r#"{"type":"a","id":"b","data":{},"da\u0074a":{}}"#,
    ] {
        let error = serde_json::from_str::<Fact>(text).expect_err("duplicate named field");
        assert!(error.to_string().contains("duplicate field"), "{error}");
    }
}

#[test]
fn owned_fields_move_without_rebuilding_business_data() {
    let value = json!({"data":{"nested":["original"]},"id":"b","type":"item"});
    let ptr = value["data"]["nested"][0].as_str().unwrap().as_ptr();
    let fact = Fact::try_from(value).expect("named record");
    assert_eq!(ptr, fact.data["nested"][0].as_str().unwrap().as_ptr());
}

#[test]
fn structure_is_checked_before_fact_admission() {
    use rules::fact::Shape;
    for (input, expected) in [
        (json!(["item", "a", {}]), Shape::Object),
        (json!(null), Shape::Object),
        (json!({"id":0, "x":false}), Shape::Missing("type")),
        (json!({"id":0, "type":null}), Shape::Text("type")),
        (json!({"type":"item","other":{}}), Shape::Missing("id")),
        (json!({"type":"item","id":42}), Shape::Text("id")),
        (
            json!({"id":"a","type":"item","other":{}}),
            Shape::Missing("data"),
        ),
        (
            json!({"type":"item","id":"a","data":{},"z":1,"a.b":2}),
            Shape::Extra("a.b".into()),
        ),
    ] {
        assert!(serde_json::from_str::<Fact>(&input.to_string()).is_err());
        assert!(serde_json::from_value::<Fact>(input.clone()).is_err());
        assert_eq!(Fact::try_from(input).unwrap_err(), expected);
    }
    for data in [json!(null), json!([]), json!(25)] {
        let input = json!({"id":"a","data":data,"type":"item"});
        let fact = Fact::try_from(input.clone()).expect("data is present");
        assert_eq!(fact, serde_json::from_value::<Fact>(input).unwrap());
        assert_eq!(fact.data, data);
    }
}
