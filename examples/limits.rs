use std::error::Error;

use rules::{Compiler, Fact, Limits, error::Code};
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
    let mut limits = Limits::default();
    limits.compile.max_rules = 1;
    limits.run.max_facts = 1;
    let engine = Compiler::with_limits(limits).compile(RULES)?;
    assert_eq!(engine.limits(), limits.run);
    let error = engine
        .execute(vec![
            Fact::new("value", "value-1", json!({})),
            Fact::new("value", "value-2", json!({})),
        ])
        .expect_err("two facts must exceed max_facts");

    assert_eq!(error.code(), Code::ResourceLimitExceeded);
    println!("{error}");

    Ok(())
}
