use std::error::Error;

use rules::{Engine, ErrorCode, Fact, Output};
use serde_json::json;

fn rules(policy: &str) -> String {
    json!({
        "schemaVersion": "1.0",
        "id": "policy_rules",
        "hitPolicy": policy,
        "rules": [
            {
                "id": "low",
                "salience": 1,
                "when": [{ "type": "order", "as": "order" }],
                "then": []
            },
            {
                "id": "high",
                "salience": 10,
                "when": [{ "type": "order", "as": "order" }],
                "then": []
            }
        ]
    })
    .to_string()
}

fn execute(policy: &str) -> Result<Output, rules::Error> {
    Engine::from_json(rules(policy))?.execute(Fact::new("order", "order-1", json!({})))
}

fn rule_ids(output: &Output) -> Vec<&str> {
    output
        .matched
        .iter()
        .map(|matched| matched.rule_id.as_str())
        .collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let all = execute("all")?;
    let first = execute("first")?;
    let priority = execute("priority")?;
    let unique = execute("unique").expect_err("unique must reject multiple hits");

    assert_eq!(rule_ids(&all), vec!["high", "low"]);
    assert_eq!(rule_ids(&first), vec!["high"]);
    assert_eq!(rule_ids(&priority), vec!["high"]);
    assert_eq!(unique.code(), &ErrorCode::HitPolicyConflict);

    println!("all: {:?}", rule_ids(&all));
    println!("first: {:?}", rule_ids(&first));
    println!("priority: {:?}", rule_ids(&priority));
    println!("unique: {unique}");

    Ok(())
}
