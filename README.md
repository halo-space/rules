# rules

A Rust workspace with a Fact-based decision engine and a separate lightweight
DAG orchestration runtime.

See the [workspace documentation](https://github.com/halo-space/rules/blob/main/docs/README.md) for current contracts, migration notes and historical designs.

## Quick start

The package is `halo-rules`. Import it as `rules`. Version 0.18.0 accepts JSON
text and owned JSON values through `Engine::build`.

### From crates.io

```toml
[dependencies]
rules = { package = "halo-rules", version = "=0.18.0" }
serde_json = "1"
```

### Run from crates.io

Save this as `src/main.rs` and run `cargo run` with the dependency above.

```rust
use rules::{Engine, Fact};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let engine = Engine::build(r#"{
        "schemaVersion":"1.0", "id":"orders", "rules":[{
            "id":"high_risk_order",
            "when":[{"type":"order","as":"order","where":"order.amount >= 10000"}],
            "then":[]
        }]
    }"#)?;
    let order = Fact::new("order", "order-1", json!({"amount": 10000}));
    assert_eq!(engine.execute(order)?.matched[0].rule_id, "high_risk_order");
    Ok(())
}
```

### From source

Put the application next to this `rules` checkout.

```toml
[dependencies]
rules = { package = "halo-rules", path = "../rules" }
serde_json = "1"
```

### Run

Save this as `src/main.rs` and run `cargo run` with the source dependency.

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
    let engine = Engine::build(rule_json)?;
    let order = Fact::new("order", "order-1", json!({"amount": 10000}));
    let decision = engine.execute(order)?;
    assert_eq!(decision.matched[0].rule_id, "high_risk_order");
    Ok(())
}
```

## Workspace API

For DAG orchestration, see
the [Flow quick start](https://github.com/halo-space/rules/tree/main/flows#quick-start).
Both crates require Rust 1.97.0 or later and use Edition 2024. See
the [capability matrix](https://github.com/halo-space/rules/blob/main/docs/capabilities.md)
for the responsibilities of each crate and the host.

### Building an engine

Use `Engine::build(source)?` for default execution. Reuse a `Compiler` when
validating definitions, setting limits, registering functions or sharing plans.

| Task | Call |
|---|---|
| Use default limits | `let compiler = Compiler::new();` |
| Set limits | `let compiler = Compiler::with_limits(limits);` |
| Validate only | `compiler.validate(source)?` |
| Compile | `compiler.compile(source)?` |
| Reuse cached plans | `compiler.compile_cached(source, &cache)?` |

Each entry accepts JSON text or an owned `serde_json::Value`.
`&str` and `&String` borrow the document for the call. The compiler
checks its UTF-8 byte length, including whitespace, before parsing or copying
the text. A repeated key reports `InvalidSchema` with the decoded path in
`error.path()`, for example `rules[0].then[0].payload.qty`. The message
keeps the original line and column of the second key.
The engine and cache own their plans.
Owned values are checked against compact JSON bytes and cannot recover
overwritten keys. Both forms sort object keys recursively, retain array order
and reject a 128th nested container. See the [order batch](examples/batch.rs).

The engine prepares read-only `payloads` in declaration order when building
the plan. A payload may use earlier declarations. An invalid expression or
type fails construction with its source path. Runs share the prepared values.
Rule-local `vars` resolve on demand against the current facts.

`limits.run.max_vars_bytes` defaults to 32 MiB per
candidate or action. It counts the compact JSON size of results owned by lazy
variables. Borrowed fact fields and payloads add no bytes. Aliases share their
source. An excessive store reports `variable bytes` at the source variable's
expression. The per-value and host call limits still apply.

When evaluating the next operand, the engine keeps previously
evaluated fields borrowed, even inside array literals. The engine
limits owned values waiting on each evaluation stack to 16 MiB for static
payloads (`limits.compile.max_pending_bytes`) and 32 MiB for runtime
expressions (`limits.run.max_pending_bytes`). Version 0.16.0 leaves both
limits disabled. To apply the same protection there, set them explicitly.
An excess reports `pending bytes` before the next operand runs.
Set either field to `usize::MAX` to disable just that check. These limits
measure compact JSON bytes. The host still controls process memory and
concurrency. All reached arguments count at their full compact JSON size.

`limits.compile.max_payload_bytes` defaults to 4 MiB for the combined compact JSON
values, excluding declaration names. It also bounds each temporary array
during preparation. Computed values respect `limits.compile.max_expression_depth` across
declarations. These compile limits participate in cache lookup.

### Independent decisions

Both `Fact` and `Vec<Fact>` implement `rules::fact::Input`. Host types can
implement `into_facts(self) -> Result<Vec<Fact>, rules::Error>` to supply
their own inputs. Use `engine.execute(vec![user, order])` to match related
facts together.

`engine.check(&order)?` keeps the original fact
available for `engine.execute(order)`. For a `Vec<Fact>` named `orders`, use
`engine.check(&orders)?` to check the whole group. Pass a slice directly
with `engine.check(&orders[..])?`. Use `engine.check_batch(&orders)` for
independent facts, or `engine.check_batch(orders.chunks(32))` for groups.
Checks are lazy in a batch. Execution validates the input again.

Deserialize JSON directly into `Fact` or `Decision`. Each fact must be a
named object like `{"type":"order","id":"a","data":{"items":[]}}`.
Positional records are rejected. For an intact owned `serde_json::Value`,
`Fact::try_from(value)` moves the fields and returns `rules::fact::Shape`
on a malformed record. The engine checks nonblank identity, uniqueness,
object data and limits during preflight or execution.

Invalid-data and duplicate-identity diagnostics display
`<omitted>` in place of each `type` or `id` longer than 64 UTF-8 bytes.
Use the error code and `error.path()` to locate the rejected fact.
Validation, matching and byte accounting use the complete identity.

When reading a decision or a standalone result record, use named objects
with only the declared fields. This also applies to fact references inside
bindings and to rule statistics. Put business fields such as `amount` inside
a command's `args` or an event's `payload`. Both must be objects. Their
members and an update's `value` can hold any JSON value, including arrays.

The decoder preserves literal keys such as `"$serde_json::private::Number"` alongside
high-precision numbers. It rejects duplicate business keys after unescaping.
The decoder also requires unique binding names per match or command.
For example, `"o"` and `"\u006f"` name the same binding. Send the original JSON to
the typed decoder so it can detect duplicates before any key is overwritten.
For a `serde_json::Value` field in your own record, use
`#[serde(deserialize_with = "rules::json::field")]`. A value already converted
by another decoder cannot recover the original object.

Use `engine.batch(orders)` for independent decisions. Each item can itself
be a vector of related facts. The iterator pulls one input at a time and
returns a separate `Result<Decision, Error>` with fresh limits. Handle items
individually to continue after errors, or collect into `Result<Vec<_>, _>`
to stop at the first failure. See [batch](examples/batch.rs).

Dropping a `Fact` safely releases deeply nested
data, including unread items in an owned batch. To move out its fields, use
`let (kind, id, data) = fact.into_parts();`. The caller owns the raw JSON
value after this transfer. Check untrusted input before cloning, printing or
serializing it.

For asynchronous components, Flow supports ordered message batches, bounded
concurrency and explicit source joins. See the
[document example](https://github.com/halo-space/rules/blob/main/flows/examples/join.rs).

### Validate, inspect and explain

- `compiler.validate(source)` runs the same checks and static payload preparation
  as construction. Use it when the caller only needs a diagnostic. Compile
  directly when the next step is execution.
- `compiler.with_fields("order", [("amount", Type::Number)])`
  checks field paths and known type conflicts during compilation. Import
  `rules::inspect::Type`. Without declarations, paths keep their dynamic
  behavior. The host validates incoming facts. See the [order example](examples/fields.rs).
- `engine.inspect()` lists payload and variable dependencies, fact types,
  field reads, function calls, assignment targets, events and commands. It
  requires no input facts and calls no functions.
- `engine.explain(facts)?` runs once and returns `report.decision` plus one
  row per rule in source order. Compare `hits` and `selected` to see policy
  filtering. The last reached pattern shows where matching stopped.
  `report.reached()` counts the pattern stages reached. With two patterns
  and an empty first match, `stats.patterns` is 2 and `reached()` is 1.

For totals alone, read `decision.stats`. After `explain`, use
`report.decision.stats` from that same run. An observer can also read these
counts in `on_complete` without retaining individual events.

See [the explanation example](examples/explain.rs). Both views borrow the
engine and support JSON serialization. Only `explain` collects the extra
execution rows.

A failed explanation returns `rules::explain::Failure`.
Its `error` contains the original boxed `rules::Error`. Its `steps` contain
zero-based rule and pattern indexes, candidate totals and binding counts.
An interrupted pattern has `bindings: None`. A completed empty match has
`Some(0)`. The log is bounded by the plan's pattern declarations and never
contains facts or a partial decision. `execute` still returns `rules::Error`.

Definition errors preserve the original field and array
positions. For example, an invalid rank points to `rules[0].rank` in
`error.path()`, the compile location and `error.info().path()`. Text, JSON
values and cached compilation use the same paths.

Template errors include keys and array indexes in `error.path()`, for example
`rules[0].then[0].payload.detail[0].price`. Keys containing punctuation use
JSON string subscripts such as `args["unit.price"]`. A failure inside a
variable retains the variable's declaration path. A resource limit keeps
its budget name in `error.location()`. For example, with `max_facts = 1`,
a second Fact exceeds the `facts` limit at `facts[1]`. Both `check` and
`execute` preserve this index in the error snapshot.

For transport, serialize `error.info()` and decode it as `rules::error::Info`.
The snapshot and its `location` require named objects with known fields.
Use `ruleId` exactly. Keep host versions and metadata outside the snapshot.
Optional fields may be absent. Upgrade readers before sending new fields.

### Import a decision table

From a source checkout, convert the [orders CSV](https://github.com/halo-space/rules/tree/main/tools/table)
to ordinary rule JSON. The importer validates the definition without executing it.
Use `map` to retain the source rows and columns in a separate JSON file.

```sh
cargo run --quiet --manifest-path tools/table/Cargo.toml -- \
  orders priority tools/table/orders/rules.csv > orders.json
cargo run --quiet --manifest-path tools/table/Cargo.toml -- \
  map orders priority tools/table/orders/rules.csv > orders.map.json
```

### Test rules with JSON cases

From a source checkout, run the [case runner](https://github.com/halo-space/rules/tree/main/tools/cases)
against the included orders.

```sh
cargo run --quiet --manifest-path tools/cases/Cargo.toml -- \
  tools/cases/orders/rules.json tools/cases/orders/cases.json
```

The runner compiles once with fixed function stubs. It checks selected matches,
updates, events, commands and expected errors without dispatching any work.
It exits with 1 on assertion failures or 2 on setup and reporting errors.
This standalone tool is available in the repository.

To review a candidate against the same frozen facts and stubs, run the
comparison from this source checkout.

```sh
cargo run --quiet --manifest-path tools/cases/Cargo.toml -- compare \
  tools/cases/orders/rules.json tools/cases/orders/candidate.json \
  tools/cases/orders/cases.json
```

This example intentionally exits with 1. Two cases change and two stay the
same. The JSON report distinguishes all matches from policy selections,
tracks action order across updates, events and commands, and compares
final facts and errors. Exit 0 means identical behavior for the given inputs.
Use the assertion command above to check business expectations.

Both commands stage reports in memory and use an automatically removed
temporary file beyond 1 MiB of encoded rows. If the JSON `cases` array
exceeds 32 MiB, the tool finishes counting, exits with 2 and leaves stdout
empty. The diagnostic on stderr identifies the first case over the limit
and the final counts. Split the suite to retrieve the details.

Use the same runner to find gaps in a suite. The example includes a missing
fact type, a condition that never matches, a rule filtered out by policy and
a selected rule. The report lists the disabled declaration separately.

```sh
cargo run --quiet --manifest-path tools/cases/Cargo.toml -- coverage \
  tools/cases/orders/coverage.json tools/cases/orders/samples.json
```

Coverage counts successful cases and individual bindings separately. Gaps
alone exit with 0. Failed executions are reported separately and exit with
1, even when an assertion expects that error. Invalid setup or compilation
exits with 2. The host decides which gaps should block a release.

### Pure functions

Register trusted callbacks on a local `rules::Compiler` before calling
`compiler.validate(source)` or `compiler.compile(source)`. The compiler fixes
each name and arity at build time. Each engine retains only the callbacks
its runtime expressions use. The [function example](examples/functions.rs)
normalizes a product code in a payload and in a condition.

Set `max_calls` (100,000), `max_call_bytes` (4 MiB cumulative return bytes)
and `max_args_bytes` (8 MiB per argument array) independently on `limits.compile`
and `limits.run`. An oversized argument list fails before the callback starts.
Static result depth follows `compile.max_expression_depth`. Runtime result
depth follows `run.max_value_depth`.
The host must bound the work inside a callback and guarantee purity.
The default constructors, shared cache and `flows::decision::register` use
built-ins only. A host can supply its own compiler to
`flows::decision::Factory::new(compiler)` and register it in a local registry.

### Observation

For live metrics, pass a caller-owned `rules::Observer`. Use
`rules::observer::Collector` to retain events or `rules::observer::Tracing`
to forward them with the `tracing` feature enabled. Both adapters implement
the same observer trait.

In this checkout, an observer can implement `on_matches` and `on_selection`
to inspect borrowed `rules::observer::Hits` before and after policy selection.
Each row identifies the rule and its bindings by input position. Both callbacks
default to doing nothing. Selection precedes the individual hit callbacks.

Hit and action events retained by the collector share
the compiled rule ID as `Arc<str>`. Compare `rule_id.as_ref()` with a string
literal. Existing `on_hit` and `on_action` callbacks still receive `&str`.
To keep IDs beyond the run, override `on_rule` and clone the shared ID in
`rules::observer::Rule::Hit` or `Rule::Action`. Overriding `on_rule` replaces
the default dispatch to those two callbacks. A reused collector keeps its
previous events. Use a fresh collector to limit the history to one execution.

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

### Cache and limits

Applications that repeatedly load definitions can explicitly share a cache:

```rust
use rules::{Cache, Compiler};

let cache = Cache::new(128)?;
let compiler = Compiler::new();
let engine = compiler.compile_cached(rule_json, &cache)?;
let decision = engine.execute(Fact::new("order", "order-1", json!({ "amount": 10000 })))?;
```

The cache holds immutable plans. Each execution has its own facts and decision.
`Engine::build` and `compiler.compile` always compile directly. If you register
a host function or supply a field list, `compile_cached` also compiles directly
and leaves the cache untouched, even for unrelated definitions. Reuse the
returned engine for repeated executions.

`Cache::new` also caps the estimated size at 64 MiB. Use
`Cache::with_bytes(128, 16 * 1024 * 1024)?` to change that cap.
`cache.bytes()` sums the compact rule definitions and prepared payload values.
It excludes the compiled AST and allocation overhead. The cache evicts the
least recently used plans until both limits fit. A plan larger than
`cache.max_bytes()` runs without displacing existing entries. The cache keeps
plans in access order. Each hit and each eviction take expected constant time
for a fixed key size. Call `cache.clear()` for full invalidation after a
successful version switch. Existing engines keep their immutable plans and
remain executable. Selective invalidation is done by replacing the caller-owned
cache instance.

Compilation and execution use finite defaults. Applications can override them
without adding operational fields to Rule IR:

```rust
use rules::{Compiler, Limits};

let mut limits = Limits::default();
limits.compile.max_rules = 500;
limits.run.max_facts = 100_000;
limits.run.max_visits = 2_000_000;

let engine = Compiler::with_limits(limits).compile(rule_json)?;
assert_eq!(engine.limits(), limits.run);
```

`limits.compile` bounds the definition, expressions and prepared payloads.
The complete group participates in cache identity. `limits.run` bounds each
input, evaluation, match and decision. Changing only this group allows plan
reuse. See the [limits example](examples/limits.rs).

`limits.compile.max_expression_depth` defaults to 64. Syntax nesting and
expression tree depth each have a hard ceiling of 127. Parentheses increase
nesting only. A flat chain of binary operations can still exceed the tree
depth limit. Both failures return `ResourceLimitExceeded` with the original
definition path. See [expression depth](https://github.com/halo-space/rules/blob/main/docs/expression-language.md#解析深度).

Input and output budgets count compact JSON. Rule text also has a raw UTF-8 byte limit. Each input to `Engine::batch` has independent
execution limits. Use `Engine::check_batch` for lazy admission results without
matching rules or running actions.

| Limit | Default | Scope |
| --- | ---: | --- |
| `run.max_fact_bytes` | 4 MiB | One fact's `data` |
| `run.max_input_bytes` | 32 MiB | Entire fact array, including `type`, `id`, `data` and punctuation, before matching |
| `run.max_value_bytes` | 8 MiB | One runtime expression result, including a temporary value |
| `run.max_value_depth` | 64 | Nested arrays and objects in a runtime value |
| `compile.max_args_bytes`, `run.max_args_bytes` | 8 MiB | One argument array during compilation or execution |
| `run.max_updates`, `run.max_events`, `run.max_commands` | 100,000 each | Independent counts across selected hits in one execution |
| `run.max_decision_bytes` | 32 MiB | Complete decision, including final facts and stats |

### Results and actions

Before each `assign`, `event` or `invoke`, the engine checks the corresponding
update, event or command count. An exhausted limit stops the run before
that action evaluates expressions, calls registered functions or renders
a template. Only committed items count. Each batch item starts with fresh
limits.

Each event includes `rule_id` (JSON `ruleId`), `name` and `payload`. The rule
ID distinguishes same-name events and counts toward the output limit before
template evaluation.

Each `Fact.data` is limited to 127 nested containers,
including the root object. Admission and assignment enforce this limit.
Expression values and host results respect the smaller of their phase limit
and 127. Reading a field applies the expression limit only to the value read.
See the [depth rules](https://github.com/halo-space/rules/blob/main/docs/api.md#规则数据深度).

Before sending a record, use
`rules::json::encode(&record, max_bytes)?`. Pass the outermost record and send
the returned bytes directly. The default JSON decoder allows 127 nested
containers in the whole document. A single fact leaves 126 for `data`,
while a decision leaves 124 for each fact's `data`. Local execution limits
remain independent. See the [transport example](https://github.com/halo-space/rules/blob/main/flows/examples/wire.rs).

Templates check remaining output space as they append text and build containers.
If a fragment exceeds the budget, later expressions are skipped. The engine
checks the full decision after the last action and returns no partial result.

An equality join applies `run.max_value_bytes` to both operands and the
boolean result, even for a non-match. If an index cannot safely skip a
comparison, the matcher scans in order and preserves short-circuiting.
`stats.visits` and `run.max_visits` include candidates inspected while
building the index and any subsequent scan.

`stats.patterns` counts every pattern declared by enabled rules, including
stages skipped after an earlier empty match.
`stats.bindings` sums the outputs of all reached patterns, including bindings
retained by `exists` and `not`. If two orders match and neither has a payment,
a two-pattern join records two bindings and zero hits. `max_bindings` applies
to each individual pattern's output. `run.max_total_bindings` limits the sum
across enabled rules to 1,000,000 by default.
A batch starts a fresh counter for each input. Even `first` applies after
matching. `stats.hits` counts hits before the policy runs and `stats.selected`
counts those selected for execution.

Expression source, tokens, parser/AST depth, and AST nodes are checked during
construction. Fact count, matcher candidate visits, partial bindings, and
aggregate hits are checked during execution. An excess returns
`rules::error::Code::ResourceLimitExceeded` without a partial decision.

`==`, `!=`, `in`, `not in` and `list.contains` check object
key sets first, then compare values in ascending order of decoded key names.
An earlier mismatch skips later type errors even with `serde_json/preserve_order`.
Arrays and search candidates keep their original order.

Integer comparisons, membership and equality joins preserve all digits of
JSON integers. For inputs outside `i64::MIN` through `u64::MAX`, enable
`serde_json`'s `arbitrary_precision` feature in the host before decoding.
Digits lost to earlier rounding cannot be recovered. Decimals and exponent
notation use floating-point semantics. See [integer comparisons](https://github.com/halo-space/rules/blob/main/docs/expression-language.md#整数比较).

Integer literals range from `i64::MIN` through `u64::MAX`.
Negation, addition, subtraction, multiplication and remainder keep
that result range for ordinary integers. When an input exceeds that range,
integer operands and results must fit `i128`. A nonzero integer remainder
has the dividend's sign. Division and mixed floating operations require
lossless conversion of integer inputs to `f64`. Floating results can round.
See [arithmetic](https://github.com/halo-space/rules/blob/main/docs/expression-language.md#字面量与算术).

An `assign` target must be a writable path such as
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
fields and unsupported semantic options are rejected during `Engine::build`.

## Examples

See the [examples guide](examples/README.md) for individual features and business scenarios.

```bash
cargo run -p halo-rules --example complete_workflow
cargo run -p halo-rules --example order_business
cargo run -p halo-flows --example decision
cargo run -p halo-flows --example join
```
