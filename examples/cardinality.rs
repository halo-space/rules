use std::error::Error;

use rules::{Engine, Fact};
use serde_json::json;

const RULES: &str = r#"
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
    },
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

fn main() -> Result<(), Box<dyn Error>> {
    let decision = Engine::from_json(RULES)?.execute(vec![
        Fact::new("user", "user-1", json!({})),
        Fact::new("user", "user-2", json!({})),
        Fact::new(
            "order",
            "order-1",
            json!({ "userId": "user-1", "amount": 6000, "status": "paid" }),
        ),
        Fact::new(
            "order",
            "order-2",
            json!({ "userId": "user-2", "amount": 100, "status": "blocked" }),
        ),
    ])?;

    let matched = decision
        .matched
        .iter()
        .map(|matched| matched.rule_id.as_str())
        .collect::<Vec<_>>();

    assert_eq!(
        matched,
        vec!["user_has_large_order", "user_without_blocked_order"]
    );
    println!("matched rules: {matched:?}");

    Ok(())
}
