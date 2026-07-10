# rules

A Rust rules engine focused on decision logic and lightweight rule orchestration.

Current baseline:

- Rust 1.97.0
- Edition 2024
- JSON Rule IR first
- OpenSpec-style change tracking under `openspec/`
- Internal expression engine for `where` parsing and JSON-backed evaluation
- Simple matcher for condition-only rules
- Hit policy ordering: `all` / `first` / `priority` / `unique`
- Action executor for `assign`, `event`, and command-producing `invoke`
- Strict Rule IR validation for schema `1.0` and stateless execution
- Pattern cardinality: `one` / `exists` / `not`
- Compile-time expression reference and action-template validation
- Numeric arithmetic, array membership, and built-in pure functions
- Caller-owned bounded Plan cache with canonical JSON keys
- Execution-local fact type index for matcher candidate lookup
- Ordered Alpha/Join predicates with execution-local Alpha reuse
- Conservative Beta equality lookup for homogeneous string and boolean keys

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

Applications that repeatedly load definitions can explicitly share a cache:

```rust
use rules::Cache;

let cache = Cache::new(128)?;
let engine = Engine::from_json_cached(rule_json, &cache)?;
let output = engine.execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))?;
```

`Engine::from_json` remains uncached. The cache stores immutable Plans only;
facts and execution output are isolated per `execute` call.

`invoke` renders a directed command into `Output.invocations`; the host or a
future Flow Runtime is responsible for external side effects:

```json
{
  "type": "invoke",
  "name": "risk.notify",
  "args": { "orderId": "{{order.id}}" }
}
```

Facts use the canonical JSON envelope when serialized:

```json
{
  "type": "order",
  "id": "order-1",
  "data": { "amount": 10000 }
}
```

The current runtime accepts schema version `1.0` in `stateless` mode. Unknown
fields and unsupported semantic options are rejected during `Engine::from_json`.
