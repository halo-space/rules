use rules::{Engine, Fact};
use serde_json::json;

#[test]
fn exists_produces_one_hit_even_when_multiple_facts_match() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "cardinality_rules",
      "rules": [
        {
          "id": "user_has_large_order",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "candidate",
              "cardinality": "exists",
              "where": "candidate.userId == user.id && candidate.amount >= 5000"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("exists rule should compile")
        .execute(vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new(
                "order",
                "order-1",
                json!({ "userId": "user-1", "amount": 6000 }),
            ),
            Fact::new(
                "order",
                "order-2",
                json!({ "userId": "user-1", "amount": 7000 }),
            ),
        ])
        .expect("exists rule should execute");

    assert_eq!(decision.matched.len(), 1);
}

#[test]
fn not_matches_only_when_no_candidate_satisfies_condition() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "cardinality_rules",
      "rules": [
        {
          "id": "user_without_blocked_order",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "candidate",
              "cardinality": "not",
              "where": "candidate.userId == user.id && candidate.status == 'blocked'"
            }
          ],
          "then": []
        }
      ]
    }
    "#;
    let engine = Engine::from_json(input).expect("not rule should compile");

    let without_order = engine
        .execute(Fact::new("user", "user-1", json!({})))
        .expect("not rule should execute");
    let with_blocked_order = engine
        .execute(vec![
            Fact::new("user", "user-1", json!({})),
            Fact::new(
                "order",
                "order-1",
                json!({ "userId": "user-1", "status": "blocked" }),
            ),
        ])
        .expect("not rule should execute");

    assert_eq!(without_order.matched.len(), 1);
    assert_eq!(with_blocked_order.matched.len(), 0);
}
