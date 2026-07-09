# rules

A Rust rules engine focused on decision logic and lightweight rule orchestration.

Current baseline:

- Rust 1.96.1
- Edition 2024
- JSON Rule IR first
- OpenSpec-style change tracking under `openspec/`
- Internal expression engine for `where` parsing and JSON-backed evaluation
- Simple matcher for condition-only rules
- Hit policy ordering: `all` / `first` / `priority` / `unique`
- Action executor for `assign`, `event`, and registry-backed `invoke`

Current public API:

```rust
use rules::{Engine, Fact};
use serde_json::json;

let rule_json = r#"
{
  "schemaVersion": "1.0",
  "id": "order_risk_rules",
  "rules": [
    {
      "id": "high_risk_order",
      "salience": 10,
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

let engine = Engine::from_json(rule_json)?;
let output = engine.execute(vec![Fact::new("order", "order-1", json!({ "amount": 10000 }))])?;
assert_eq!(output.matched[0].rule_id, "high_risk_order");
```

Registered actions can be called with `invoke`:

```rust
let output = Engine::from_json(rule_json)?
    .action("risk.notify", |args| {
        Ok(json!({
            "accepted": true,
            "orderId": args["orderId"]
        }))
    })
    .execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))?;
```
