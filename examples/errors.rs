use std::error::Error;

use rules::error::Phase;
use rules::{Engine, ErrorCode, Fact};
use serde_json::json;

fn main() -> Result<(), Box<dyn Error>> {
    let invalid_reference = r#"
    {
      "schemaVersion": "1.0",
      "id": "invalid_reference",
      "rules": [{
        "id": "check_order",
        "when": [{"type": "order", "as": "order", "where": "ordr.amount > 0"}],
        "then": []
      }]
    }
    "#;
    let compile_error = Engine::from_json(invalid_reference)
        .expect_err("unknown references must fail during compilation");
    assert_eq!(compile_error.code(), &ErrorCode::UnknownPatternReference);
    assert_eq!(compile_error.rule_id(), Some("check_order"));

    let action_error_rules = r#"
    {
      "schemaVersion": "1.0",
      "id": "action_errors",
      "rules": [{
        "id": "write_review",
        "when": [{"type": "order", "as": "order"}],
        "then": [
          {"type": "assign", "target": "order.review.status", "value": "'required'"}
        ]
      }]
    }
    "#;
    let action_error = Engine::from_json(action_error_rules)?
        .execute(Fact::new("order", "order-1", json!({"review": "scalar"})))
        .expect_err("invalid intermediate paths must fail during the action");
    assert_eq!(action_error.code(), &ErrorCode::ActionTargetNotFound);
    let location = action_error.location().expect("action location is present");
    assert_eq!(location.phase(), Phase::Action);
    assert_eq!(location.path(), "rules[0].then[0]");

    println!("compile error: {compile_error}");
    println!("action error: {action_error}");
    Ok(())
}
