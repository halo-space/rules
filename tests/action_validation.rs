use rules::{Engine, Fact};
use serde_json::json;

#[test]
fn action_error_path_uses_original_rule_sequence() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "path_rules",
      "rules": [
        {
          "id": "disabled",
          "enabled": false,
          "when": [{ "type": "order", "as": "order" }],
          "then": []
        },
        {
          "id": "failing_action",
          "when": [{ "type": "order", "as": "order" }],
          "then": [
            { "type": "assign", "target": "order.nested.value", "value": "1" }
          ]
        }
      ]
    }
    "#;

    let error = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new("order", "order-1", json!({ "nested": 1 })))
        .expect_err("invalid nested target must fail");

    assert_eq!(error.path(), Some("rules[1].then[0]"));
    assert_eq!(error.rule_id(), Some("failing_action"));
}
