use std::error::Error;

use rules::{Engine, Fact};
use serde_json::json;

const RULES: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "presence_rules",
  "rules": [{
    "id": "inspect_optional_fields",
    "when": [{
      "type": "order",
      "as": "order",
      "where": "exists(order.status) && is_null(order.status) && is_missing(order.profile.phone) && is_missing(order.items[4]) && order.items[0].price == 12 && order.profile?.phone == null"
    }],
    "then": []
  }]
}
"#;

fn main() -> Result<(), Box<dyn Error>> {
    let decision = Engine::from_json(RULES)?.execute(Fact::new(
        "order",
        "order-1",
        json!({
            "status": null,
            "profile": {"email": "a@example.com"},
            "items": [{"price": 12}]
        }),
    ))?;

    assert_eq!(decision.matched.len(), 1);
    println!("presence rule matched: {}", decision.matched[0].rule_id);
    Ok(())
}
