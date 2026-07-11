use std::error::Error;

use rules::{Engine, ErrorCode, Fact, Limits};
use serde_json::json;

const RULES: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "limited_rules",
  "rules": [
    {
      "id": "any_value",
      "when": [{ "type": "value", "as": "value" }],
      "then": []
    }
  ]
}
"#;

fn main() -> Result<(), Box<dyn Error>> {
    let limits = Limits {
        max_facts: 1,
        ..Limits::default()
    };
    let engine = Engine::from_json_with_limits(RULES, limits)?;
    let error = engine
        .execute(vec![
            Fact::new("value", "value-1", json!({})),
            Fact::new("value", "value-2", json!({})),
        ])
        .expect_err("two facts must exceed max_facts");

    assert_eq!(error.code(), &ErrorCode::ResourceLimitExceeded);
    println!("{error}");

    Ok(())
}
