use rules::{Compiler, Engine, Fact, Limits, error::Code};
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

    let decision = Engine::build(input)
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
            ("user-1", "order-2"),
            ("user-1", "order-1"),
            ("user-2", "order-3"),
        ]
    );
}

#[test]
fn numeric_join_uses_lookup_and_preserves_representation_and_order() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "numeric_beta_rules",
      "rules": [
        {
          "id": "numeric_user_orders",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "order",
              "where": "order.userKey == user.key && order.active == true"
            }
          ],
          "then": []
        }
      ]
    }
    "#;
    let mut limits = Limits::default();
    limits.run.max_visits = 14;

    let decision = Compiler::with_limits(limits)
        .compile(input)
        .expect("rule should compile")
        .execute(vec![
            Fact::new("user", "user-1", json!({ "key": 1.0 })),
            Fact::new("order", "order-1a", json!({ "userKey": 1, "active": true })),
            Fact::new("order", "order-x1", json!({ "userKey": 11 })),
            Fact::new(
                "user",
                "user-2",
                json!({ "key": 9_223_372_036_854_775_808.0 }),
            ),
            Fact::new(
                "order",
                "order-2a",
                json!({ "userKey": 9_223_372_036_854_775_808_u64, "active": true }),
            ),
            Fact::new(
                "order",
                "order-1b",
                json!({ "userKey": 1.0, "active": true }),
            ),
            Fact::new("order", "order-x2", json!({ "userKey": 12 })),
            Fact::new(
                "order",
                "order-2b",
                json!({ "userKey": 9_223_372_036_854_775_808.0, "active": true }),
            ),
            Fact::new("order", "order-x3", json!({ "userKey": 13 })),
            Fact::new("order", "order-x4", json!({ "userKey": 14 })),
        ])
        .expect("numeric lookup should stay within the candidate budget");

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
fn numeric_lookup_preserves_large_integer_precision_boundaries() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "numeric_boundary_rules",
      "rules": [
        {
          "id": "exact_numeric_join",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "order",
              "where": "order.userKey == user.key"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let decision = Engine::build(input)
        .expect("rule should compile")
        .execute(vec![
            Fact::new(
                "user",
                "precision-user",
                json!({ "key": 9_007_199_254_740_993_u64 }),
            ),
            Fact::new("user", "max-user", json!({ "key": u64::MAX })),
            Fact::new(
                "order",
                "rounded-order",
                json!({ "userKey": 9_007_199_254_740_992.0 }),
            ),
            Fact::new(
                "order",
                "precision-order",
                json!({ "userKey": 9_007_199_254_740_993_u64 }),
            ),
            Fact::new(
                "order",
                "above-max-order",
                json!({ "userKey": 18_446_744_073_709_551_616.0 }),
            ),
            Fact::new("order", "max-order", json!({ "userKey": u64::MAX })),
        ])
        .expect("numeric boundary join should execute");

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
            ("precision-user", "precision-order"),
            ("max-user", "max-order"),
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

    let decision = Engine::build(input)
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

    assert_eq!(decision.matched.len(), 1);
    assert_eq!(decision.matched[0].bindings["order"].id, "order-matched");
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

    let error = Engine::build(input)
        .expect("rule should compile")
        .execute(vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new("order", "order-invalid", json!({ "userId": 1 })),
            Fact::new("order", "order-matched", json!({ "userId": "user-1" })),
        ])
        .expect_err("heterogeneous keys must use strict expression evaluation");

    assert_eq!(error.code(), Code::ExpressionEvaluation);
    assert_eq!(error.rule_id(), Some("strict_join"));
}

#[test]
fn indexed_numeric_join_state_is_rebuilt_for_each_execution() {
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
              "where": "order.userKey == user.key"
            }
          ],
          "then": []
        }
      ]
    }
    "#;
    let engine = Engine::build(input).expect("rule should compile");

    let first = engine
        .execute(vec![
            Fact::new("user", "user-1", json!({ "key": 1.0 })),
            Fact::new("order", "order-1", json!({ "userKey": 1 })),
        ])
        .expect("first execution should succeed");
    let second = engine
        .execute(vec![
            Fact::new("user", "user-2", json!({ "key": 2 })),
            Fact::new("order", "order-2", json!({ "userKey": 2.0 })),
        ])
        .expect("second execution should succeed");

    assert_eq!(first.matched[0].bindings["order"].id, "order-1");
    assert_eq!(second.matched[0].bindings["order"].id, "order-2");
}

#[test]
fn a_single_equality_reads_any_prefix_and_keeps_all_bindings() {
    for (condition, key) in [("i.key == u.key", "a"), ("o.key == i.key", "b")] {
        let source = json!({"schemaVersion":"1.0","id":"wide","rules":[{
            "id":"join","when":[
                {"type":"user","as":"u"},{"type":"order","as":"o"},
                {"type":"item","as":"i","where":condition}
            ],"then":[{"type":"event","event":"selected",
                "payload":{"path":"{{u.key}}/{{o.key}}/{{i.key}}"}}]
        }]});
        let engine = Engine::build(source).unwrap();
        let run = |other| {
            engine.execute(vec![
                Fact::new("user", "user", json!({"key":"a"})),
                Fact::new("order", "order", json!({"key":"b"})),
                Fact::new("item", "skip", json!({"key":other})),
                Fact::new("item", "chosen", json!({"key":key})),
            ])
        };
        let decision = run(json!("c")).unwrap();
        // Two prefix visits, both index entries, then the chosen candidate.
        assert_eq!(decision.stats.visits, 5);
        assert_eq!(decision.matched[0].bindings.len(), 3);
        assert_eq!(decision.matched[0].bindings["i"].id, "chosen");
        assert_eq!(decision.events[0].payload["path"], format!("a/b/{key}"));
        let error = run(json!(1)).unwrap_err();
        assert_eq!(error.code(), Code::ExpressionEvaluation);
        assert_eq!(error.location().unwrap().path(), "rules[0].when[2].where");
        assert_eq!(run(json!("c")).unwrap(), decision);
    }
}
