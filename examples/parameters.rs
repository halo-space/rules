use std::error::Error;

use rules::{Engine, Fact};
use serde_json::json;

const RULES: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "parameter_rules",
  "payloads": [
    {"name": "vipMinimum", "value": 10000}
  ],
  "rules": [
    {
      "id": "mark_high_risk",
      "vars": [
        {"name": "riskScore", "expression": "order.amount / 1000"}
      ],
      "when": [
        {
          "type": "order",
          "as": "order",
          "where": "order.amount >= vipMinimum && riskScore >= 10"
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
            "score": "{{riskScore}}"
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
        json!({"amount": 12_000}),
    ))?;

    assert_eq!(decision.matched.len(), 1);
    assert_eq!(decision.facts[0].data["riskLevel"], json!("high"));
    assert_eq!(decision.events[0].name, "RiskDetected");
    println!("{}", serde_json::to_string_pretty(&decision)?);

    Ok(())
}
