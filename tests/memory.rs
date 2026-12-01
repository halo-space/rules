use rules::{Engine, Fact};
use serde_json::json;

#[test]
fn indexed_candidates_preserve_multi_fact_binding_order() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "memory_rules",
      "rules": [
        {
          "id": "user_order_join",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "order",
              "where": "order.userId == user.id"
            }
          ],
          "then": []
        }
      ]
    }
    "#;
    let engine = Engine::from_json(input).expect("rule should compile");

    let decision = engine
        .execute(vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("order", "order-2", json!({ "userId": "user-2" })),
            Fact::new("order", "order-1", json!({ "userId": "user-1" })),
            Fact::new("user", "user-2", json!({})),
        ])
        .expect("rule should execute");

    assert_eq!(decision.matched.len(), 2);
    assert_eq!(decision.matched[0].bindings["user"].id, "user-1");
    assert_eq!(decision.matched[0].bindings["order"].id, "order-1");
    assert_eq!(decision.matched[1].bindings["user"].id, "user-2");
    assert_eq!(decision.matched[1].bindings["order"].id, "order-2");
}

#[test]
fn memory_is_rebuilt_for_each_execution() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "memory_rules",
      "rules": [
        {
          "id": "has_order",
          "when": [{ "type": "order", "as": "order" }],
          "then": []
        }
      ]
    }
    "#;
    let engine = Engine::from_json(input).expect("rule should compile");

    let with_order = engine
        .execute(Fact::new("order", "order-1", json!({})))
        .expect("rule should execute");
    let without_order = engine
        .execute(Fact::new("user", "user-1", json!({})))
        .expect("rule should execute");

    assert_eq!(with_order.matched.len(), 1);
    assert_eq!(without_order.matched.len(), 0);
}
