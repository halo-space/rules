# rules

A Rust workspace with a Fact-based decision engine and a separate lightweight
DAG orchestration runtime.

## Quick start

The package is `halo-rules`. Import the library as `rules`. Pick one
dependency block for your application's `Cargo.toml`.

### From crates.io

```toml
[dependencies]
rules = { package = "halo-rules", version = "=0.3.0" }
serde_json = "1"
```

### From source

Put the application next to this `rules` checkout.

```toml
[dependencies]
rules = { package = "halo-rules", path = "../rules" }
serde_json = "1"
```

### Run

Save this as `src/main.rs` and run `cargo run`. Both dependencies support
this example.

```rust
use rules::{Engine, Fact};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rule_json = r#"
    {
      "schemaVersion": "1.0",
      "id": "orders",
      "rules": [{
        "id": "high_risk_order",
        "rank": 10,
        "when": [{"type": "order", "as": "order", "where": "order.amount >= 10000"}],
        "then": []
      }]
    }
    "#;
    let engine = Engine::from_json(rule_json)?;
    let order = Fact::new("order", "order-1", json!({"amount": 10000}));
    let decision = engine.execute(order)?;
    assert_eq!(decision.matched[0].rule_id, "high_risk_order");
    Ok(())
}
```

## Workspace API

For DAG orchestration, see
the [Flow quick start](https://github.com/halo-space/rules/tree/main/flows#quick-start).
The two libraries can be consumed separately.

The 0.3 API prepares read-only `payloads` in declaration order when building
the plan. A payload may use earlier declarations. An invalid expression or
type fails construction with its source path. Runs share the prepared values.
Rule-local `vars` still resolve on demand against the current facts.

`Limits.max_payload_bytes` defaults to 4 MiB for the combined compact JSON
values, excluding declaration names. It also bounds each temporary array
during preparation. Computed values respect `max_expression_depth` across
declarations. These compile limits participate in cache lookup.

### Independent decisions

Use `engine.execute(vec![user, order])` to match related facts together.
Use `engine.batch(orders)` for independent decisions. Each item can itself
be a vector of related facts. The iterator pulls one input at a time and
returns a separate `Result<Decision, Error>` with fresh limits. Handle items
individually to continue after errors, or collect into `Result<Vec<_>, _>`
to stop at the first failure. See [batch](examples/batch.rs).

For asynchronous components, Flow supports ordered message batches, bounded
concurrency and explicit source joins. See the
[document example](https://github.com/halo-space/rules/blob/main/flows/examples/join.rs).

### Validate, inspect and explain

- `Engine::validate(source)` runs the same checks and static payload preparation
  as construction. Use it when the caller only needs a diagnostic. Compile
  directly when the next step is execution.
- `engine.inspect()` lists payload and variable dependencies, fact types,
  field reads, function calls, assignment targets, events and commands. It
  requires no input facts and calls no functions.
- `engine.explain(facts)?` runs once and returns `report.decision` plus one
  row per rule in source order. Compare `hits` and `selected` to see policy
  filtering. The last reached pattern shows where matching stopped.

See [the explanation example](examples/explain.rs). Both views borrow the
engine and support JSON serialization. Only `explain` collects the extra
execution rows. The normal `Decision` format is unchanged.

### Pure functions

Register trusted callbacks on a local `rules::Compiler` before calling
`compiler.validate(source)` or `compiler.compile(source)`. The compiler fixes
each name and arity at build time. Each engine retains only the callbacks
its runtime expressions use. The [function example](examples/functions.rs)
normalizes a product code in a payload and in a condition.

Each compilation and each run gets its own budget of `Limits.max_calls`
(100,000) and `Limits.max_call_bytes` (4 MiB of cumulative JSON results).
The host must bound the work inside a callback and guarantee purity.
The default constructors, shared cache and Flow decision adapter use
built-ins only.

### Baseline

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
- Separate `halo-flows` package (`flows` library) with compiled relation routing and a `decision` adapter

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
RUSTUP_TOOLCHAIN=stable cargo run --example batch
RUSTUP_TOOLCHAIN=stable cargo run --example expression
RUSTUP_TOOLCHAIN=stable cargo run --example explain
RUSTUP_TOOLCHAIN=stable cargo run --example functions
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
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example decision
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example join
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

`Limits` also bounds aggregate rules, patterns, actions, Fact data, events,
invocations, updates and the serialized `Decision`. The engine checks cumulative
bytes as it appends matches and action results. It checks the full compact JSON
against `max_decision_bytes` after the last action, including final facts and
stats. A failure returns an error without a partial decision.

`stats.bindings` sums the outputs of all reached patterns, including bindings
retained by `exists` and `not`. If two orders match and neither has a payment,
a two-pattern join records two bindings and zero hits. `max_bindings` applies
to each individual pattern's output. `stats.hits` counts hits before the policy
runs and `stats.selected_hits` counts those selected for execution.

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
