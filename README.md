# rules

A Rust workspace with a Fact-based decision engine and a separate lightweight
DAG orchestration runtime.

## Quick start

The package is `halo-rules`. Import the library as `rules`. Pick one
dependency block for your application's `Cargo.toml`.

### From crates.io

```toml
[dependencies]
rules = { package = "halo-rules", version = "=0.7.0" }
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
The two libraries can be consumed separately. The quick start above uses
published APIs. The following sections describe the 0.4 source checkout.

### Structured definitions

If the host already owns a `serde_json::Value`, use `Engine::from_value(value)?`
or `Engine::from_value_with_limits(value, limits)?`. For host functions, call
`compiler.compile_value(value)?`. These paths check compact JSON bytes and
compile the value directly. See the [order batch](examples/batch.rs).

Use `from_json` for incoming JSON text. It checks the original byte count,
including whitespace, and rejects duplicate keys before decoding. A value
cannot recover overwritten keys. Both forms sort object keys recursively,
retain array order and reject a 128th nested container.

The engine prepares read-only `payloads` in declaration order when building
the plan. A payload may use earlier declarations. An invalid expression or
type fails construction with its source path. Runs share the prepared values.
Rule-local `vars` still resolve on demand against the current facts.

`Limits.max_payload_bytes` defaults to 4 MiB for the combined compact JSON
values, excluding declaration names. It also bounds each temporary array
during preparation. Computed values respect `max_expression_depth` across
declarations. These compile limits participate in cache lookup.

### Independent decisions

Both `Fact` and `Vec<Fact>` implement `rules::fact::Input`. Host types can
implement `into_facts(self) -> Result<Vec<Fact>, rules::Error>` to supply
their own inputs. Use `engine.execute(vec![user, order])` to match related
facts together.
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
  `report.reached()` counts the pattern stages reached. With two patterns
  and an empty first match, `stats.patterns` is 2 and `reached()` is 1.

See [the explanation example](examples/explain.rs). Both views borrow the
engine and support JSON serialization. Only `explain` collects the extra
execution rows.

In the 0.4 checkout, a failed explanation returns `rules::explain::Failure`.
Its `error` contains the original boxed `rules::Error`. Its `steps` contain
zero-based rule and pattern indexes, candidate totals and binding counts.
An interrupted pattern has `bindings: None`. A completed empty match has
`Some(0)`. The log is bounded by the plan's pattern declarations and never
contains facts or a partial decision. `execute` still returns `rules::Error`.

Template errors include keys and array indexes in `error.path()`, for example
`rules[0].then[0].payload.detail[0].price`. Keys containing punctuation use
JSON string subscripts such as `args["unit.price"]`. A failure inside a
variable retains the variable's declaration path. A resource limit keeps
its budget name in `error.location()`.

### Pure functions

Register trusted callbacks on a local `rules::Compiler` before calling
`compiler.validate(source)` or `compiler.compile(source)`. The compiler fixes
each name and arity at build time. Each engine retains only the callbacks
its runtime expressions use. The [function example](examples/functions.rs)
normalizes a product code in a payload and in a condition.

Each compilation and each run gets its own budget of `Limits.max_calls`
(100,000) and `Limits.max_call_bytes` (4 MiB of cumulative JSON results).
A single argument list is limited to 8 MiB of compact JSON, including the
brackets and commas. An oversized call fails before the callback starts.
The host must bound the work inside a callback and guarantee purity.
The default constructors, shared cache and `flows::decision::register` use
built-ins only. A host can supply its own compiler to
`flows::decision::Factory::new(compiler)` and register it in a local registry.

### Baseline

- Rust 1.97.0
- Edition 2024
- JSON Rule IR first
- OpenSpec-style change tracking under `openspec/`
- Rule IR schema parsing is owned by an internal version type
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

The cache holds immutable plans. Each execution has its own facts and decision.
`Engine::from_json` compiles directly. Both paths sort definition object keys
recursively and keep array order, including when a dependency enables
`serde_json/preserve_order`.

`Cache::new` also caps the estimated size at 64 MiB. Use
`Cache::with_bytes(128, 16 * 1024 * 1024)?` to change that cap.
`cache.bytes()` sums the compact rule definitions and prepared payload values.
It excludes the compiled AST and allocation overhead. The cache evicts the
least recently used plans until both limits fit. A plan larger than
`cache.max_bytes()` runs without displacing existing entries. The cache keeps
plans in access order. Each hit and each eviction take expected constant time
for a fixed key size.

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

When upgrading from 0.3, remove `max_evaluations`, `max_frontiers` and
`max_dependencies` from `Limits` literals. These fields applied only to the
experimental incremental matcher. The public engine uses a scan, with no
per-fact revision history.

Byte limits count compact JSON. Each input to `Engine::batch` has independent
execution limits.

| Limit | Default | Scope |
| --- | ---: | --- |
| `max_fact_bytes` | 4 MiB | One fact's `data` |
| `max_input_bytes` | 32 MiB | Entire fact array, including `type`, `id`, `data` and punctuation, before matching |
| `max_value_bytes` | 8 MiB | One runtime expression result, including a temporary value |
| `max_value_depth` | 64 | Nested arrays and objects in a runtime value |
| `max_args_bytes` | 8 MiB | One argument array during compilation or execution |
| `max_decision_bytes` | 32 MiB | Complete decision, including final facts and stats |

Each event includes `rule_id` (JSON `ruleId`), `name` and `payload`. The rule
ID distinguishes same-name events and counts toward the output limit before
template evaluation. This is a required field in the 0.4 event format.

Templates check remaining output space as they append text and build containers.
If a fragment exceeds the budget, later expressions are skipped. The engine
checks the full decision after the last action and returns no partial result.

`stats.patterns` counts every pattern declared by enabled rules, including
stages skipped after an earlier empty match.
`stats.bindings` sums the outputs of all reached patterns, including bindings
retained by `exists` and `not`. If two orders match and neither has a payment,
a two-pattern join records two bindings and zero hits. `max_bindings` applies
to each individual pattern's output. `stats.hits` counts hits before the policy
runs and `stats.selected` counts those selected for execution.

Expression source, tokens, parser/AST depth, and AST nodes are checked during
construction. Fact count, matcher candidate visits, partial bindings, and
aggregate hits are checked during execution. An excess returns
`rules::error::Code::ResourceLimitExceeded` without a partial decision.

Integer literals range from `i64::MIN` through `u64::MAX`. Division returns
a floating-point value. An `assign` target must be a writable path such as
`order.items[0]['unit-price']`. Only plain identifiers can follow a dot.

Each `assign` produces an `Update` in `decision.updates`. Each `invoke` renders
a `Command` in `decision.commands` for the host to dispatch. In JSON, `commands`
is the ordered array and `stats.commands` is its length. One selected hit can
produce several commands. The action in the rule still uses `invoke`.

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
