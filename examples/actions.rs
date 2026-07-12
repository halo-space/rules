use std::error::Error;

use rules::{Engine, Fact};
use serde_json::json;

const RULES: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "action_rules",
  "rules": [
    {
      "id": "handle_high_risk_order",
      "when": [
        {
          "type": "order",
          "as": "order",
          "where": "order.amount >= 10000"
        }
      ],
      "then": [
        {
          "type": "assign",
          "target": "order.riskLevel",
          "value": "'high'"
        },
        {
          "type": "event",
          "event": "RiskDetected",
          "payload": {
            "orderId": "{{order.id}}",
            "riskLevel": "{{order.riskLevel}}"
          }
        },
        {
          "type": "invoke",
          "name": "risk.notify",
          "args": {
            "orderId": "{{order.id}}",
            "riskLevel": "{{order.riskLevel}}"
          }
        }
      ]
    }
  ]
}
"#;

fn main() -> Result<(), Box<dyn Error>> {
    let decision = Engine::from_json(RULES)?.execute(Fact::new(
        "order",
        "order-1",
        json!({ "amount": 12_000 }),
    ))?;

    assert_eq!(decision.facts[0].data["riskLevel"], json!("high"));
    assert_eq!(decision.events[0].name, "RiskDetected");
    assert_eq!(decision.invocations[0].name, "risk.notify");
    println!("{}", serde_json::to_string_pretty(&decision)?);

    Ok(())
}
