use rules::{Engine, Error, ErrorCode, ExecutionStats, Fact, Observer, evaluate};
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
    assert_eq!(decision.events.len(), 0);
    assert_eq!(decision.updated_facts.len(), 0);
    assert_eq!(decision.invocations.len(), 0);
    assert_eq!(decision.stats.rules_considered, 1);
    assert_eq!(decision.stats.patterns_considered, 1);
    assert_eq!(decision.stats.hits_produced, 1);
    assert_eq!(decision.stats.selected_hits, 1);
}

#[test]
fn payloads_are_available_to_patterns_and_actions() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "payload_rules",
      "payloads": [
        {"name":"threshold","type":"number","value":100},
        {"name":"label","expression":"'high'"}
      ],
      "rules": [{
        "id":"mark",
        "when":[{"type":"order","as":"order","where":"order.amount >= threshold"}],
        "then":[{"type":"assign","target":"order.risk","value":"label"}]
      }]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("payloads should compile")
        .execute(Fact::new("order", "order-1", json!({"amount":100})))
        .expect("payloads should execute");
    assert_eq!(decision.matched.len(), 1);
    assert_eq!(decision.facts[0].data["risk"], json!("high"));
}

#[test]
fn payload_references_must_point_to_earlier_declarations() {
    let input = r#"{"schemaVersion":"1.0","id":"bad_payloads","payloads":[{"name":"a","expression":"b"},{"name":"b","value":1}],"rules":[{"id":"r","when":[{"type":"order","as":"order"}],"then":[]}] }"#;
    let error = Engine::from_json(input).expect_err("later payload references must fail");
    assert_eq!(error.code(), &ErrorCode::UnknownPatternReference);
}

#[test]
fn vars_are_available_to_patterns_and_actions() {
    let input = r#"
    {
      "schemaVersion":"1.0",
      "id":"local_rules",
      "payloads":[{"name":"minimum","value":10}],
      "rules":[{
        "id":"mark",
        "vars":[
          {"name":"large","expression":"order.amount >= minimum"},
          {"name":"label","expression":"'large'"}
        ],
        "when":[{"type":"order","as":"order","where":"large == true"}],
        "then":[{"type":"assign","target":"order.label","value":"label"}]
      }]
    }
    "#;
    let decision = Engine::from_json(input)
        .expect("vars should compile")
        .execute(Fact::new("order", "order-1", json!({"amount":10})))
        .expect("vars should execute");
    assert_eq!(decision.matched.len(), 1);
    assert_eq!(decision.facts[0].data["label"], json!("large"));
}

#[test]
fn local_parameter_dependency_chains_are_evaluated_in_declaration_order() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "local_chain",
      "rules": [{
        "id": "chain",
        "vars": [
          {"name": "base", "expression": "order.amount + 1"},
          {"name": "threshold", "expression": "base + 1"},
          {"name": "limit", "expression": "threshold + 1"}
        ],
        "when": [{
          "type": "order",
          "as": "order",
          "where": "order.amount < limit"
        }],
        "then": []
      }]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("local dependency chain should compile")
        .execute(Fact::new("order", "order-1", json!({"amount": 1})))
        .expect("local dependency chain should execute");

    assert_eq!(decision.matched.len(), 1);
}

#[test]
fn action_errors_include_structured_location() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "diagnostic_rules",
      "rules": [{
        "id": "bad_action",
        "when": [{"type": "order", "as": "order"}],
        "then": [
          {"type": "event", "event": "before"},
          {"type": "assign", "target": "order.risk.level", "value": "1"}
        ]
      }]
    }
    "#;

    let error = Engine::from_json(input)
        .expect("rule should compile")
        .execute(rules::Fact::new(
            "order",
            "order-1",
            json!({"risk": "scalar"}),
        ))
        .expect_err("assigning below a scalar should fail");

    let location = error.location().expect("location should be present");
    assert_eq!(location.phase(), rules::ErrorPhase::Action);
    assert_eq!(location.path(), "rules[0].then[1]");
}

#[derive(Default)]
struct RecordingObserver {
    events: Vec<String>,
    complete: Option<ExecutionStats>,
}

impl Observer for RecordingObserver {
    fn on_start(&mut self, rule_set_id: &str, fact_count: usize) {
        self.events
            .push(format!("start:{rule_set_id}:{fact_count}"));
    }

    fn on_hit(&mut self, rule_id: &str) {
        self.events.push(format!("hit:{rule_id}"));
    }

    fn on_action(&mut self, rule_id: &str, action_index: usize) {
        self.events.push(format!("action:{rule_id}:{action_index}"));
    }

    fn on_error(&mut self, _error: &Error) {
        self.events.push("error".to_owned());
    }

    fn on_complete(&mut self, stats: &ExecutionStats) {
        self.events.push("complete".to_owned());
        self.complete = Some(*stats);
    }
}

#[test]
fn observer_receives_deterministic_success_callbacks() {
    let engine = Engine::from_json(RULE_JSON).expect("valid rule json");
    let mut observer = RecordingObserver::default();
    engine
        .execute_with_observer(
            Fact::new("order", "order-1", json!({ "amount": 10000 })),
            &mut observer,
        )
        .expect("execution should work");

    assert_eq!(
        observer.events,
        [
            "start:order_risk_rules:1",
            "hit:high_risk_order",
            "complete",
        ]
    );
    assert_eq!(
        observer.complete.expect("completion stats").selected_hits,
        1
    );
}

#[test]
fn observer_receives_failure_without_completion() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "observer_failure",
      "rules": [{
        "id": "fail",
        "when": [{"type": "order", "as": "order"}],
        "then": [{"type": "assign", "target": "order.risk.level", "value": "1"}]
      }]
    }
    "#;
    let engine = Engine::from_json(input).expect("rule should compile");
    let mut observer = RecordingObserver::default();
    let error = engine
        .execute_with_observer(
            Fact::new("order", "order-1", json!({"risk": "scalar"})),
            &mut observer,
        )
        .expect_err("action should fail");

    assert_eq!(error.code(), &ErrorCode::ActionTargetNotFound);
    assert_eq!(
        observer.events,
        ["start:observer_failure:1", "hit:fail", "error"]
    );
    assert!(observer.complete.is_none());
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

    assert_eq!(decision.matched.len(), 0);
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

    assert_eq!(decision.matched.len(), 0);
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
