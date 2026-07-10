use rules::{Engine, ErrorCode, Fact};
use serde_json::json;

#[test]
fn equality_join_preserves_binding_and_candidate_order() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "beta_rules",
      "rules": [
        {
          "id": "active_user_orders",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "order",
              "where": "order.userId == user.id && order.active == true"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let output = Engine::from_json(input)
        .expect("rule should compile")
        .execute(vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new(
                "order",
                "order-2",
                json!({ "userId": "user-1", "active": true }),
            ),
            Fact::new("user", "user-2", json!({})),
            Fact::new(
                "order",
                "order-x",
                json!({ "userId": "user-1", "active": false }),
            ),
            Fact::new(
                "order",
                "order-3",
                json!({ "userId": "user-2", "active": true }),
            ),
            Fact::new(
                "order",
                "order-1",
                json!({ "userId": "user-1", "active": true }),
            ),
        ])
        .expect("rule should execute");

    let bindings = output
        .matched
        .iter()
        .map(|matched| {
            (
                matched.bindings["user"].id.as_str(),
                matched.bindings["order"].id.as_str(),
            )
        })
        .collect::<Vec<_>>();

    assert_eq!(
        bindings,
        vec![
            ("user-1", "order-2"),
            ("user-1", "order-1"),
            ("user-2", "order-3"),
        ]
    );
}

#[test]
fn false_join_short_circuits_invalid_later_alpha_predicate() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "beta_rules",
      "rules": [
        {
          "id": "enabled_user_order",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "order",
              "where": "order.userId == user.id && order.enabled"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let output = Engine::from_json(input)
        .expect("rule should compile")
        .execute(vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new(
                "order",
                "order-skipped",
                json!({ "userId": "user-2", "enabled": 1 }),
            ),
            Fact::new(
                "order",
                "order-matched",
                json!({ "userId": "user-1", "enabled": true }),
            ),
        ])
        .expect("false Join should skip the invalid later predicate");

    assert_eq!(output.matched.len(), 1);
    assert_eq!(output.matched[0].bindings["order"].id, "order-matched");
}

#[test]
fn heterogeneous_join_keys_fall_back_and_preserve_type_errors() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "beta_rules",
      "rules": [
        {
          "id": "strict_join",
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

    let error = Engine::from_json(input)
        .expect("rule should compile")
        .execute(vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("order", "order-invalid", json!({ "userId": 1 })),
            Fact::new("order", "order-matched", json!({ "userId": "user-1" })),
        ])
        .expect_err("heterogeneous keys must use strict expression evaluation");

    assert_eq!(error.code(), &ErrorCode::ExpressionEvaluation);
    assert_eq!(error.rule_id(), Some("strict_join"));
}

#[test]
fn indexed_join_state_is_rebuilt_for_each_execution() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "beta_rules",
      "rules": [
        {
          "id": "user_order",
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

    let first = engine
        .execute(vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("order", "order-1", json!({ "userId": "user-1" })),
        ])
        .expect("first execution should succeed");
    let second = engine
        .execute(vec![
            Fact::new("user", "user-2", json!({})),
            Fact::new("order", "order-2", json!({ "userId": "user-2" })),
        ])
        .expect("second execution should succeed");

    assert_eq!(first.matched[0].bindings["order"].id, "order-1");
    assert_eq!(second.matched[0].bindings["order"].id, "order-2");
}
