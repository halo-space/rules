use rules::{Engine, Fact};
use serde_json::json;

#[test]
fn exists_produces_one_hit_even_when_multiple_facts_match() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "mode_rules",
      "rules": [
        {
          "id": "user_has_large_order",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "candidate",
              "mode": "exists",
              "where": "candidate.userId == user.id && candidate.amount >= 5000"
            }
          ],
          "then": []
        }
      ]
    }
    "#;

    let decision = Engine::build(input)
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
      "id": "mode_rules",
      "rules": [
        {
          "id": "user_without_blocked_order",
          "when": [
            { "type": "user", "as": "user" },
            {
              "type": "order",
              "as": "candidate",
              "mode": "not",
              "where": "candidate.userId == user.id && candidate.status == 'blocked'"
            }
          ],
          "then": []
        }
      ]
    }
    "#;
    let engine = Engine::build(input).expect("not rule should compile");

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

#[test]
fn leading_negations_do_not_bind_or_persist() -> Result<(), rules::Error> {
    let engine = Engine::build(json!({"schemaVersion":"1.0","id":"checks","rules":[
        {"id":"clear","when":[{"type":"hold","as":"h","mode":"not"}],"then":[]},
        {"id":"allow","when":[
            {"type":"hold","as":"h","mode":"not"},
            {"type":"ban","as":"b","mode":"not"},
            {"type":"user","as":"u"}
        ],"then":[]}
    ]}))?;
    let empty = engine.execute(vec![])?;
    assert_eq!(empty.matched.len(), 1);
    assert!(empty.matched[0].bindings.is_empty());
    let user = Fact::new("user", "a", json!({}));
    let initial = engine.execute(user.clone())?;
    assert_eq!(initial.matched.len(), 2);
    assert_eq!(initial.matched[1].bindings.len(), 1);
    assert_eq!(initial.matched[1].bindings["u"].id, "a");
    for (kind, count) in [("ban", 1), ("hold", 0)] {
        let result = engine.execute(vec![user.clone(), Fact::new(kind, "x", json!({}))])?;
        assert_eq!(result.matched.len(), count);
    }
    assert_eq!(engine.execute(user)?, initial);
    Ok(())
}

#[test]
fn witnesses_short_circuit_per_binding() -> Result<(), rules::Error> {
    for mode in ["exists", "not"] {
        let engine = Engine::build(json!({"schemaVersion":"1.0","id":"checks","rules":[
            {"id":"flag","when":[
                {"type":"user","as":"u"},
                {"type":"flag","as":"f","mode":mode,"where":"f.user == u.id && f.active"}
            ],"then":[]}
        ]}))?;
        let mut facts = vec![
            Fact::new("flag", "one", json!({"user":"a","active":true})),
            Fact::new("flag", "bad", json!({"user":"a","active":1})),
            Fact::new("user", "a", json!({})),
            Fact::new("user", "b", json!({})),
        ];
        let result = engine.execute(facts.clone())?;
        assert_eq!(result.matched.len(), 1);
        assert_eq!(result.matched[0].bindings.len(), 1);
        assert_eq!(
            result.matched[0].bindings["u"].id,
            if mode == "exists" { "a" } else { "b" }
        );
        facts.swap(0, 1);
        let error = engine
            .execute(facts)
            .expect_err("invalid flag before witness");
        assert_eq!(error.code(), rules::error::Code::ExpressionEvaluation);
        assert_eq!(error.path(), Some("rules[0].when[1].where"));
    }
    Ok(())
}
