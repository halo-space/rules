use std::error::Error;

use rules::{Fact, evaluate};
use serde_json::json;

const SOURCE: &str = r#"
{
  "schemaVersion": "1.0",
  "id": "operator_examples",
  "rules": [
    {
      "id": "all_operators",
      "when": [
        {
          "type": "calculation",
          "as": "value",
          "where": "!value.disabled && -value.offset == 2 && value.left + value.right == 7 && value.left - value.right == 3 && value.left * value.right == 10 && value.left / value.right == 2.5 && value.left % value.right == 1 && value.left != value.right && value.left > value.right && value.left >= 5 && value.right < value.left && value.right <= 2 && value.status in ['ready'] && value.status not in ['blocked'] && (value.ready || value.override)"
        }
      ],
      "then": []
    }
  ]
}
"#;

fn main() -> Result<(), Box<dyn Error>> {
    let decision = evaluate(
        SOURCE,
        Fact::new(
            "calculation",
            "calculation-1",
            json!({
                "disabled": false,
                "offset": -2,
                "left": 5,
                "right": 2,
                "status": "ready",
                "ready": true,
                "override": false
            }),
        ),
    )?;

    assert_eq!(decision.matched.len(), 1);
    println!("matched rule: {}", decision.matched[0].rule_id);

    Ok(())
}
