# rules

A Rust workspace with a Fact-based decision engine and a separate lightweight
DAG orchestration runtime.

The published package is `halo-rules`; the library target remains `rules`.

```toml
[dependencies]
rules = { package = "halo-rules", version = "0.2" }
```

Current baseline:

- Rust 1.97.0
- Edition 2024
- JSON Rule IR first
- OpenSpec-style change tracking under `openspec/`
- Internal schema parsing is owned by `schema::Version`
- Internal expression engine for `where` parsing and JSON-backed evaluation
- Stateless multi-Fact matcher with ordered Alpha/Join predicates
- Hit policy ordering: `all` / `first` / `priority` / `unique`
- Action executor for `assign`, `event`, and command-producing `invoke`
- Strict Rule IR validation for schema `1.0` and stateless execution
- Pattern mode: `one` / `exists` / `not`
- Compile-time expression reference and action-template validation
- Numeric arithmetic, array membership, and built-in pure functions
- Caller-owned bounded Plan cache with canonical JSON keys
- Execution-local fact type index for matcher candidate lookup
- Ordered Alpha/Join predicates with execution-local Alpha reuse
- Conservative Beta equality lookup for string, boolean, numeric, and composite keys
- Criterion matcher baselines for Alpha, scalar/composite Beta lookup, fallback, and mode
- Finite per-expression, fact, candidate-visit, binding, and hit limits
- Separate `flows` crate with compiled relation routing and a `decision` adapter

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
      "rank": 10,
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
let decision = engine.execute(vec![Fact::new("order", "order-1", json!({ "amount": 10000 }))])?;
assert_eq!(decision.matched[0].rule_id, "high_risk_order");
```

For tracing and metrics, pass a caller-owned synchronous observer:

```rust
struct Metrics;
impl rules::Observer for Metrics {}

let mut metrics = Metrics;
let decision = engine.execute_with_observer(
    Fact::new("order", "order-1", json!({ "amount": 10000 })),
    &mut metrics,
)?;
```

Assignment targets require existing intermediate objects. The final field may
be new, but a path such as `order.risk.level` fails when `risk` is missing or
is not an object.

## Examples

Runnable examples live in [`examples/`](examples/README.md):

```bash
RUSTUP_TOOLCHAIN=stable cargo run --example complete_workflow
RUSTUP_TOOLCHAIN=stable cargo run --example basic
RUSTUP_TOOLCHAIN=stable cargo run --example expression
RUSTUP_TOOLCHAIN=stable cargo run --example scopes
RUSTUP_TOOLCHAIN=stable cargo run --example presence
RUSTUP_TOOLCHAIN=stable cargo run --example observer
RUSTUP_TOOLCHAIN=stable cargo run --example errors
RUSTUP_TOOLCHAIN=stable cargo run --example joins
RUSTUP_TOOLCHAIN=stable cargo run --example mode
RUSTUP_TOOLCHAIN=stable cargo run --example policy
RUSTUP_TOOLCHAIN=stable cargo run --example actions
RUSTUP_TOOLCHAIN=stable cargo run --example cache
RUSTUP_TOOLCHAIN=stable cargo run --example limits
RUSTUP_TOOLCHAIN=stable cargo run -p flows --example decision
```

Applications that repeatedly load definitions can explicitly share a cache:

```rust
use rules::Cache;

let cache = Cache::new(128)?;
let engine = Engine::from_json_cached(rule_json, &cache)?;
let decision = engine.execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))?;
```

`Engine::from_json` remains uncached. The cache stores immutable Plans only;
facts and execution decision are isolated per `execute` call.

Compilation and execution use finite defaults. Applications can override them
without adding operational fields to Rule IR:

```rust
use rules::Limits;

let limits = Limits {
    max_facts: 100_000,
    max_visits: 2_000_000,
    max_bindings: 10_000,
    max_hits: 20_000,
    ..Limits::default()
};

let engine = Engine::from_json_with_limits(rule_json, limits)?;
```

`Limits` also bounds aggregate rules, patterns, actions, Fact data, emitted
events, invocations, updated facts, and the serialized `Decision`. An execution
returns either a complete decision or an error; partial action output is not
returned. Successful decisions expose deterministic `stats` counters for
matching and action execution.

Expression source, tokens, parser/AST depth, and AST nodes are checked during
construction. Fact count, matcher candidate visits, partial bindings, and
aggregate hits are checked during execution; an excess returns
`ResourceLimitExceeded` and never a truncated `Decision`.

Compilation limits apply to the Rule IR document, declarations, and each
expression. The same limits are used before compilation and while executing a
decision, so oversized input fails before partial output can be returned.

`invoke` renders a directed command into `Decision.invocations`; the host or a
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
