use std::error::Error;

use rules::{Fact, evaluate};
use serde_json::json;

const RULES: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "expression_rules",
  "rules": [
    {
      "id": "eligible_user",
      "when": [
        {
          "type": "user",
          "as": "user",
          "where": "user.age + 2 >= 20 && user.level in ['vip', 'svip'] && string.startsWith(user.name, 'A') && list.contains(user.tags, 'early-access')"
        }
      ],
      "then": []
    }
  ]
}
"#;

fn main() -> Result<(), Box<dyn Error>> {
    let decision = evaluate(
        RULES,
        Fact::new(
            "user",
            "user-1",
            json!({
                "age": 18,
                "level": "vip",
                "name": "Alice",
                "tags": ["early-access", "newsletter"]
            }),
        ),
    )?;

    assert_eq!(decision.matched.len(), 1);
    println!("matched rule: {}", decision.matched[0].rule_id);

    Ok(())
}
