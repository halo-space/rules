use rules::{Engine, ErrorCode, Fact, evaluate};
use serde_json::json;

const RULE_JSON: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "order_risk_rules",
  "version": "2026-07-09",
      "rules": [
        {
          "id": "high_risk_order",
          "when": [
            {
              "type": "order",
              "as": "order",
              "where": "order.amount >= 10000"
            }
          ],
          "then": []
        }
      ]
}
"#;

#[test]
fn engine_from_json_execute_returns_decision() {
    let engine = Engine::from_json(RULE_JSON).expect("valid rule json");
    let facts = vec![Fact::new(
        "order",
        "order-1",
        json!({
            "amount": 10000
        }),
    )];

    let decision = engine.execute(facts.clone()).expect("execute should work");

    assert_eq!(decision.id, "order_risk_rules");
    assert_eq!(decision.version.as_deref(), Some("2026-07-09"));
    assert_eq!(decision.facts, facts);
    assert_eq!(decision.matched.len(), 1);
    assert_eq!(decision.matched[0].rule_id, "high_risk_order");
    assert!(decision.events.is_empty());
    assert!(decision.updated_facts.is_empty());
    assert!(decision.invocations.is_empty());
}

#[test]
fn evaluate_is_a_shortcut() {
    let decision = evaluate(
        RULE_JSON,
        Fact::new("order", "order-1", json!({ "amount": 10000 })),
    )
    .expect("evaluate should work");

    assert_eq!(decision.id, "order_risk_rules");
    assert_eq!(decision.facts.len(), 1);
    assert_eq!(decision.matched.len(), 1);
}

#[test]
fn engine_execute_does_not_match_when_where_is_false() {
    let engine = Engine::from_json(RULE_JSON).expect("valid rule json");
    let facts = vec![Fact::new(
        "order",
        "order-1",
        json!({
            "amount": 50
        }),
    )];

    let decision = engine.execute(facts).expect("execute should work");

    assert!(decision.matched.is_empty());
}

#[test]
fn engine_execute_does_not_match_missing_fact_type() {
    let engine = Engine::from_json(RULE_JSON).expect("valid rule json");
    let facts = vec![Fact::new(
        "user",
        "user-1",
        json!({
            "level": "vip"
        }),
    )];

    let decision = engine.execute(facts).expect("execute should work");

    assert!(decision.matched.is_empty());
}

#[test]
fn invalid_json_returns_invalid_json() {
    let error = Engine::from_json("{").expect_err("invalid json should fail");

    assert_eq!(error.code(), &ErrorCode::InvalidJson);
}

#[test]
fn duplicate_rule_id_returns_error() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "order_risk_rules",
      "rules": [
        { "id": "dup", "when": [], "then": [] },
        { "id": "dup", "when": [], "then": [] }
      ]
    }
    "#;

    let error = Engine::from_json(input).expect_err("duplicate id should fail");

    assert_eq!(error.code(), &ErrorCode::DuplicateRuleId);
    assert_eq!(error.rule_id(), Some("dup"));
}

#[test]
fn invalid_where_expression_returns_error() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "order_risk_rules",
      "rules": [
        {
          "id": "bad_expression",
          "when": [
            {
              "type": "order",
              "as": "order",
              "where": "order.amount >="
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let error = Engine::from_json(input).expect_err("invalid expression should fail");

    assert_eq!(error.code(), &ErrorCode::ExpressionParse);
    assert_eq!(error.rule_id(), Some("bad_expression"));
}

#[test]
fn invalid_hit_policy_returns_invalid_schema() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "order_risk_rules",
      "hitPolicy": "unknown",
      "rules": []
    }
    "#;

    let error = Engine::from_json(input).expect_err("invalid hit policy should fail");

    assert_eq!(error.code(), &ErrorCode::InvalidSchema);
}

#[test]
fn duplicate_pattern_binding_returns_error() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "order_risk_rules",
      "rules": [
        {
          "id": "bad_binding",
          "when": [
            { "type": "order", "as": "item", "where": "item.amount >= 1" },
            { "type": "user", "as": "item", "where": "item.level == 'vip'" }
          ],
          "then": []
        }
      ]
    }
    "#;

    let error = Engine::from_json(input).expect_err("duplicate binding should fail");

    assert_eq!(error.code(), &ErrorCode::DuplicatePatternBinding);
    assert_eq!(error.rule_id(), Some("bad_binding"));
}

#[test]
fn policy_sorts_by_salience_desc_then_sequence_asc() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "policy_rules",
      "hitPolicy": "all",
      "rules": [
        {
          "id": "low",
          "salience": 1,
          "when": [{ "type": "order", "as": "order", "where": "order.amount >= 1" }],
          "then": []
        },
        {
          "id": "high",
          "salience": 10,
          "when": [{ "type": "order", "as": "order", "where": "order.amount >= 1" }],
          "then": []
        }
      ]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("valid rule json")
        .execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))
        .expect("execute should work");

    let matched: Vec<_> = decision
        .matched
        .iter()
        .map(|matched| matched.rule_id.as_str())
        .collect();

    assert_eq!(matched, vec!["high", "low"]);
}

#[test]
fn hit_policy_first_keeps_first_hit() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "policy_rules",
      "hitPolicy": "first",
      "rules": [
        {
          "id": "low",
          "salience": 1,
          "when": [{ "type": "order", "as": "order", "where": "order.amount >= 1" }],
          "then": []
        },
        {
          "id": "high",
          "salience": 10,
          "when": [{ "type": "order", "as": "order", "where": "order.amount >= 1" }],
          "then": []
        }
      ]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("valid rule json")
        .execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))
        .expect("execute should work");

    assert_eq!(decision.matched.len(), 1);
    assert_eq!(decision.matched[0].rule_id, "high");
}

#[test]
fn hit_policy_priority_keeps_highest_salience_hits() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "policy_rules",
      "hitPolicy": "priority",
      "rules": [
        {
          "id": "low",
          "salience": 1,
          "when": [{ "type": "order", "as": "order", "where": "order.amount >= 1" }],
          "then": []
        },
        {
          "id": "high_a",
          "salience": 10,
          "when": [{ "type": "order", "as": "order", "where": "order.amount >= 1" }],
          "then": []
        },
        {
          "id": "high_b",
          "salience": 10,
          "when": [{ "type": "order", "as": "order", "where": "order.amount >= 1" }],
          "then": []
        }
      ]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("valid rule json")
        .execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))
        .expect("execute should work");

    let matched: Vec<_> = decision
        .matched
        .iter()
        .map(|matched| matched.rule_id.as_str())
        .collect();

    assert_eq!(matched, vec!["high_a", "high_b"]);
}

#[test]
fn hit_policy_unique_rejects_multiple_hits() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "policy_rules",
      "hitPolicy": "unique",
      "rules": [
        {
          "id": "rule_a",
          "when": [{ "type": "order", "as": "order", "where": "order.amount >= 1" }],
          "then": []
        },
        {
          "id": "rule_b",
          "when": [{ "type": "order", "as": "order", "where": "order.amount >= 1" }],
          "then": []
        }
      ]
    }
    "#;

    let error = Engine::from_json(input)
        .expect("valid rule json")
        .execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))
        .expect_err("unique should reject multiple hits");

    assert_eq!(error.code(), &ErrorCode::HitPolicyConflict);
}
