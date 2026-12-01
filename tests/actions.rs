use rules::{Engine, Fact};
use serde_json::json;

#[test]
fn assign_action_updates_fact_and_records_updated_fact() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "action_rules",
      "rules": [
        {
          "id": "assign_risk",
          "when": [
            { "type": "order", "as": "order", "where": "order.amount >= 10000" }
          ],
          "then": [
            { "type": "assign", "target": "order.riskLevel", "value": "'high'" }
          ]
        }
      ]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("valid rule json")
        .execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))
        .expect("execute should work");

    assert_eq!(decision.matched.len(), 1);
    assert_eq!(decision.updated_facts.len(), 1);
    assert_eq!(decision.updated_facts[0].path, "order.riskLevel");
    assert_eq!(decision.updated_facts[0].value, json!("high"));
    assert_eq!(decision.facts[0].data["riskLevel"], json!("high"));
}

#[test]
fn explicit_data_path_can_update_fields_named_id_or_type() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "action_rules",
      "rules": [
        {
          "id": "assign_business_id",
          "when": [
            { "type": "order", "as": "order" }
          ],
          "then": [
            { "type": "assign", "target": "order.data.id", "value": "'business-2'" }
          ]
        }
      ]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("valid rule json")
        .execute(Fact::new("order", "order-1", json!({ "id": "business-1" })))
        .expect("execute should work");

    assert_eq!(decision.facts[0].id, "order-1");
    assert_eq!(decision.facts[0].data["id"], json!("business-2"));
}

#[test]
fn assign_cannot_update_fact_envelope_identity() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "action_rules",
      "rules": [
        {
          "id": "assign_envelope_id",
          "when": [
            { "type": "order", "as": "order" }
          ],
          "then": [
            { "type": "assign", "target": "order.id", "value": "'order-2'" }
          ]
        }
      ]
    }
    "#;

    let error = Engine::from_json(input).expect_err("fact envelope must be read-only");

    assert_eq!(error.code(), &rules::ErrorCode::ActionTargetNotFound);
}

#[test]
fn assign_rejects_missing_intermediate_objects() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "strict_targets",
      "rules": [{
        "id": "assign_nested",
        "when": [{"type": "order", "as": "order"}],
        "then": [{"type": "assign", "target": "order.risk.level", "value": "'high'"}]
      }]
    }
    "#;

    let error = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new("order", "order-1", json!({})))
        .expect_err("missing intermediate object must fail");
    assert_eq!(error.code(), &rules::ErrorCode::ActionTargetNotFound);
}

#[test]
fn assign_updates_existing_array_element() {
    let input = r#"{"schemaVersion":"1.0","id":"indexed_assign","rules":[{"id":"set_price","when":[{"type":"order","as":"order"}],"then":[{"type":"assign","target":"order.items[0].price","value":"99"}]}]}"#;
    let decision = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new(
            "order",
            "order-1",
            json!({"items":[{"price": 10}]}),
        ))
        .expect("indexed assignment should work");
    assert_eq!(decision.facts[0].data["items"][0]["price"], json!(99));
}

#[test]
fn event_action_appends_event_with_rendered_payload() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "action_rules",
      "rules": [
        {
          "id": "event_risk",
          "when": [
            { "type": "order", "as": "order", "where": "order.amount >= 10000" }
          ],
          "then": [
            { "type": "assign", "target": "order.riskLevel", "value": "'high'" },
            {
              "type": "event",
              "event": "RiskDetected",
              "payload": {
                "orderId": "{{order.id}}",
                "riskLevel": "{{order.riskLevel}}",
                "message": "order {{order.id}} is {{order.riskLevel}}"
              }
            }
          ]
        }
      ]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("valid rule json")
        .execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))
        .expect("execute should work");

    assert_eq!(decision.events.len(), 1);
    assert_eq!(decision.events[0].name, "RiskDetected");
    assert_eq!(decision.events[0].payload["orderId"], json!("order-1"));
    assert_eq!(decision.events[0].payload["riskLevel"], json!("high"));
    assert_eq!(
        decision.events[0].payload["message"],
        json!("order order-1 is high")
    );
}

#[test]
fn event_can_render_the_whole_borrowed_fact_projection() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "projection_rules",
      "rules": [
        {
          "id": "project_order",
          "when": [{ "type": "order", "as": "order" }],
          "then": [
            {
              "type": "event",
              "event": "Projected",
              "payload": { "order": "{{order}}" }
            }
          ]
        }
      ]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new(
            "order",
            "order-1",
            json!({ "id": "business-id", "amount": 100 }),
        ))
        .expect("rule should execute");

    assert_eq!(
        decision.events[0].payload["order"],
        json!({
            "id": "order-1",
            "type": "order",
            "amount": 100,
            "data": { "id": "business-id", "amount": 100 }
        })
    );
}

#[test]
fn invoke_action_appends_rendered_command() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "action_rules",
      "rules": [
        {
          "id": "invoke_notify",
          "when": [
            { "type": "order", "as": "order", "where": "order.amount >= 10000" }
          ],
          "then": [
            {
              "type": "invoke",
              "name": "risk.notify",
              "args": {
                "orderId": "{{order.id}}",
                "amount": "{{order.amount}}",
                "closing": "{{ '}}' }}"
              }
            }
          ]
        }
      ]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("valid rule json")
        .execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))
        .expect("execute should work");

    assert_eq!(decision.invocations.len(), 1);
    let invocation = &decision.invocations[0];
    assert_eq!(invocation.name, "risk.notify");
    assert_eq!(invocation.rule_id, "invoke_notify");
    assert_eq!(invocation.args["orderId"], json!("order-1"));
    assert_eq!(invocation.args["amount"], json!(10000));
    assert_eq!(invocation.args["closing"], json!("}}"));
    assert_eq!(invocation.bindings["order"].fact_type, "order");
    assert_eq!(invocation.bindings["order"].id, "order-1");

    let value = serde_json::to_value(invocation).expect("invocation should serialize");
    assert_eq!(value["ruleId"], json!("invoke_notify"));
    assert_eq!(value["bindings"]["order"]["type"], json!("order"));
    assert!(value.get("output").is_none());
}

#[test]
fn matching_uses_input_snapshot_while_actions_observe_prior_assignments() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "snapshot_rules",
      "rules": [
        {
          "id": "promote",
          "salience": 20,
          "when": [
            { "type": "order", "as": "order", "where": "order.status == 'new'" }
          ],
          "then": [
            { "type": "assign", "target": "order.status", "value": "'approved'" }
          ]
        },
        {
          "id": "observe_selected_hit",
          "salience": 10,
          "when": [
            { "type": "order", "as": "order", "where": "order.status == 'new'" }
          ],
          "then": [
            {
              "type": "event",
              "event": "Observed",
              "payload": { "status": "{{order.status}}" }
            }
          ]
        },
        {
          "id": "must_not_reactivate",
          "when": [
            { "type": "order", "as": "order", "where": "order.status == 'approved'" }
          ],
          "then": [
            { "type": "event", "event": "Reactivated" }
          ]
        }
      ]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("valid rule json")
        .execute(Fact::new("order", "order-1", json!({ "status": "new" })))
        .expect("execution should work");

    assert_eq!(decision.matched.len(), 2);
    assert_eq!(decision.events.len(), 1);
    assert_eq!(decision.events[0].name, "Observed");
    assert_eq!(decision.events[0].payload["status"], json!("approved"));
    assert_eq!(decision.facts[0].data["status"], json!("approved"));
}

#[test]
fn arithmetic_and_functions_work_in_actions_and_templates() {
    let input = r#"
    {
      "schemaVersion": "1.0",
      "id": "expression_actions",
      "rules": [
        {
          "id": "calculate_total",
          "when": [
            {
              "type": "order",
              "as": "order",
              "where": "order.status in ['paid', 'settled']"
            }
          ],
          "then": [
            {
              "type": "assign",
              "target": "order.total",
              "value": "order.amount + order.fee * 2"
            },
            {
              "type": "event",
              "event": "Calculated",
              "payload": {
                "total": "{{order.total}}",
                "normalized": "{{string.upper(order.status)}}"
              }
            }
          ]
        }
      ]
    }
    "#;

    let decision = Engine::from_json(input)
        .expect("rule should compile")
        .execute(Fact::new(
            "order",
            "order-1",
            json!({ "status": "paid", "amount": 100, "fee": 5 }),
        ))
        .expect("rule should execute");

    assert_eq!(decision.facts[0].data["total"], json!(110));
    assert_eq!(decision.events[0].payload["total"], json!(110));
    assert_eq!(decision.events[0].payload["normalized"], json!("PAID"));
}
