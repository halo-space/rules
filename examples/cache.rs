use std::error::Error;

use rules::{Cache, Compiler, Fact};
use serde_json::json;

const RULES: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "cache_rules",
  "rules": [
    {
      "id": "positive_value",
      "when": [
        {
          "type": "value",
          "as": "value",
          "where": "value.amount > 0"
        }
      ],
      "then": []
    }
  ]
}
"#;

fn main() -> Result<(), Box<dyn Error>> {
    let compiler = Compiler::new();
    let cache = Cache::new(16)?;
    let first = compiler.compile_cached(RULES, &cache)?;
    let second = compiler.compile_cached(RULES, &cache)?;

    let matching = first.execute(Fact::new("value", "value-1", json!({ "amount": 1 })))?;
    let not_matching = second.execute(Fact::new("value", "value-2", json!({ "amount": 0 })))?;

    assert_eq!(cache.len(), 1);
    assert_eq!(matching.matched.len(), 1);
    assert_eq!(not_matching.matched.len(), 0);
    println!("cache entries: {} / {}", cache.len(), cache.capacity());

    Ok(())
}
