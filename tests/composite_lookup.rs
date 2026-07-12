use rules::{Engine, ErrorCode, Fact, Limits};
use serde_json::json;

const COMPOSITE_RULE: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "composite_rules",
  "rules": [
    {
      "id": "tenant_user_orders",
      "when": [
        { "type": "user", "as": "user" },
        {
          "type": "order",
          "as": "order",
          "where": "order.tenant == user.tenant && order.userKey == user.key && order.active == true"
        }
      ],
      "then": []
    }
  ]
}
"#;

#[test]
fn composite_join_uses_all_components_and_preserves_order_under_budget() {
    let limits = Limits {
        max_candidate_visits: 15,
        ..Limits::default()
    };
    let decision = Engine::from_json_with_limits(COMPOSITE_RULE, limits)
        .expect("rule should compile")
        .execute(vec![
            Fact::new(
                "user",
                "user-1",
                json!({ "tenant": "tenant-a", "key": 1.0 }),
            ),
            Fact::new(
                "order",
                "order-1a",
                json!({ "tenant": "tenant-a", "userKey": 1, "active": true }),
            ),
            Fact::new(
                "order",
                "order-x1",
                json!({ "tenant": "tenant-a", "userKey": 11, "active": true }),
            ),
            Fact::new("user", "user-2", json!({ "tenant": "tenant-a", "key": 2 })),
            Fact::new(
                "order",
                "order-2a",
                json!({ "tenant": "tenant-a", "userKey": 2.0, "active": true }),
            ),
            Fact::new(
                "order",
                "order-1-inactive",
                json!({ "tenant": "tenant-a", "userKey": 1, "active": false }),
            ),
            Fact::new(
                "order",
                "order-1b",
                json!({ "tenant": "tenant-a", "userKey": 1.0, "active": true }),
            ),
            Fact::new(
                "order",
                "order-x2",
                json!({ "tenant": "tenant-a", "userKey": 12, "active": true }),
            ),
            Fact::new(
                "order",
                "order-2b",
                json!({ "tenant": "tenant-a", "userKey": 2, "active": true }),
            ),
            Fact::new(
                "order",
                "order-x3",
                json!({ "tenant": "tenant-a", "userKey": 13, "active": true }),
            ),
        ])
        .expect("composite lookup should stay within the candidate budget");

    let bindings = decision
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
            ("user-1", "order-1a"),
            ("user-1", "order-1b"),
            ("user-2", "order-2a"),
            ("user-2", "order-2b"),
        ]
    );
}

#[test]
fn composite_join_can_resolve_different_previous_bindings() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "multi_binding_rules",
      "rules": [
        {
          "id": "account_user_orders",
          "when": [
            { "type": "account", "as": "account" },
            {
              "type": "user",
              "as": "user",
              "where": "user.accountId == account.id"
            },
            {
              "type": "order",
              "as": "order",
              "where": "order.accountId == account.id && order.userId == user.id"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("rule should compile")
        .execute(vec![
            Fact::new("account", "account-a", json!({})),
            Fact::new("user", "user-1", json!({ "accountId": "account-a" })),
            Fact::new(
                "order",
                "order-2",
                json!({ "accountId": "account-a", "userId": "user-2" }),
            ),
            Fact::new("user", "user-2", json!({ "accountId": "account-a" })),
            Fact::new(
                "order",
                "order-x",
                json!({ "accountId": "account-b", "userId": "user-1" }),
            ),
            Fact::new(
                "order",
                "order-1",
                json!({ "accountId": "account-a", "userId": "user-1" }),
            ),
        ])
        .expect("composite join should execute");

    let bindings = decision
        .matched
        .iter()
        .map(|matched| {
            (
                matched.bindings["user"].id.as_str(),
                matched.bindings["order"].id.as_str(),
            )
        })
        .collect::<Vec<_>>();

    assert_eq!(bindings, vec![("user-1", "order-1"), ("user-2", "order-2")]);
}

#[test]
fn heterogeneous_composite_component_falls_back_and_preserves_type_errors() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "composite_fallback_rules",
      "rules": [
        {
          "id": "strict_composite_join",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "order",
              "where": "order.tenant == user.tenant && order.userKey == user.key"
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
            Fact::new("user", "user-1", json!({ "tenant": "tenant-a", "key": 1 })),
            Fact::new(
                "order",
                "order-invalid",
                json!({ "tenant": "tenant-a", "userKey": "1" }),
            ),
            Fact::new(
                "order",
                "order-valid",
                json!({ "tenant": "tenant-a", "userKey": 1 }),
            ),
        ])
        .expect_err("heterogeneous component must preserve strict evaluation");

    assert_eq!(error.code(), &ErrorCode::ExpressionEvaluation);
    assert_eq!(error.rule_id(), Some("strict_composite_join"));
}

#[test]
fn composite_lookup_state_is_rebuilt_for_each_execution() {
    let engine = Engine::from_json(COMPOSITE_RULE).expect("rule should compile");

    let first = engine
        .execute(vec![
            Fact::new(
                "user",
                "user-1",
                json!({ "tenant": "tenant-a", "key": 1.0 }),
            ),
            Fact::new(
                "order",
                "order-1",
                json!({ "tenant": "tenant-a", "userKey": 1, "active": true }),
            ),
        ])
        .expect("first execution should succeed");
    let second = engine
        .execute(vec![
            Fact::new("user", "user-2", json!({ "tenant": "tenant-b", "key": 2 })),
            Fact::new(
                "order",
                "order-2",
                json!({ "tenant": "tenant-b", "userKey": 2.0, "active": true }),
            ),
        ])
        .expect("second execution should succeed");

    assert_eq!(first.matched[0].bindings["order"].id, "order-1");
    assert_eq!(second.matched[0].bindings["order"].id, "order-2");
}
