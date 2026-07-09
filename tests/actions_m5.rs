use rules::{Engine, ErrorCode, Fact};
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

    let output = Engine::from_json(input)
        .expect("valid rule json")
        .execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))
        .expect("execute should work");

    assert_eq!(output.matched.len(), 1);
    assert_eq!(output.updated_facts.len(), 1);
    assert_eq!(output.updated_facts[0].path, "order.riskLevel");
    assert_eq!(output.updated_facts[0].value, json!("high"));
    assert_eq!(output.facts[0].data["riskLevel"], json!("high"));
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

    let output = Engine::from_json(input)
        .expect("valid rule json")
        .execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))
        .expect("execute should work");

    assert_eq!(output.events.len(), 1);
    assert_eq!(output.events[0].name, "RiskDetected");
    assert_eq!(output.events[0].payload["orderId"], json!("order-1"));
    assert_eq!(output.events[0].payload["riskLevel"], json!("high"));
    assert_eq!(
        output.events[0].payload["message"],
        json!("order order-1 is high")
    );
}

#[test]
fn invoke_action_without_registry_returns_error() {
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
                "orderId": "{{order.id}}"
              }
            }
          ]
        }
      ]
    }
    "#;

    let error = Engine::from_json(input)
        .expect("valid rule json")
        .execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))
        .expect_err("invoke should require registry");

    assert_eq!(error.code(), &ErrorCode::InvokeActionNotRegistered);
}

#[test]
fn invoke_action_runs_registered_handler_and_records_output() {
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
                "amount": "{{order.amount}}"
              }
            }
          ]
        }
      ]
    }
    "#;

    let output = Engine::from_json(input)
        .expect("valid rule json")
        .action("risk.notify", |args| {
            Ok(json!({
                "accepted": true,
                "orderId": args["orderId"]
            }))
        })
        .execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))
        .expect("execute should work");

    assert_eq!(output.invocations.len(), 1);
    assert_eq!(output.invocations[0].name, "risk.notify");
    assert_eq!(output.invocations[0].output["accepted"], json!(true));
    assert_eq!(output.invocations[0].output["orderId"], json!("order-1"));
}
