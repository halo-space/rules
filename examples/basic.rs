use std::error::Error;

use rules::{Engine, Fact};
use serde_json::json;

const RULES: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "basic_rules",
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

fn main() -> Result<(), Box<dyn Error>> {
    let engine = Engine::from_json(RULES)?;
    let decision = engine.execute(Fact::new("order", "order-1", json!({ "amount": 12_000 })))?;

    assert_eq!(decision.matched.len(), 1);
    assert_eq!(decision.matched[0].rule_id, "high_risk_order");
    println!("{}", serde_json::to_string_pretty(&decision)?);

    Ok(())
}
