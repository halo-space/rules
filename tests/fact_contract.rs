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
    let engine = Engine::from_json(input).expect("rule should compile");

    let error = engine
        .execute(Fact::new("order", "order-1", json!(42)))
        .expect_err("scalar fact data must fail");

    assert_eq!(error.code(), &Code::InvalidFact);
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
    let engine = Engine::from_json(input).expect("rule should compile");

    let error = engine
        .execute(vec![
            Fact::new("order", "order-1", json!({ "amount": 1 })),
            Fact::new("order", "order-1", json!({ "amount": 2 })),
        ])
        .expect_err("duplicate fact identity must fail");

    assert_eq!(error.code(), &Code::DuplicateFactId);
}

#[test]
fn fact_json_uses_canonical_type_field() {
    let fact = Fact::new("order", "order-1", json!({ "amount": 100 }));
    let value = serde_json::to_value(fact).expect("fact should serialize");

    assert_eq!(value["type"], json!("order"));
    assert!(value.get("factType").is_none());
}
