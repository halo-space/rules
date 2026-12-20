# flows

`flows` is the orchestration layer for the workspace. It compiles a JSON DAG
once, then runs owned messages through async components by relation label. The
source checkout uses `halo-rules` 0.5. Both text compilers use `rules::json::parse`
to reject duplicate keys, including keys written with JSON escapes.

## Quick start

The package is `halo-flows`. Import the library as `flows`. Pick one
dependency block for your application's `Cargo.toml`.

### From crates.io

```toml
[dependencies]
flows = { package = "halo-flows", version = "=0.3.0" }
pollster = "0.4"
```

### From source

In an application next to the `rules` checkout, add this to `Cargo.toml`.

```toml
[dependencies]
flows = { package = "halo-flows", path = "../rules/flows" }
pollster = "0.4"
```

### Run

Save this as `src/main.rs` and run `cargo run`.

```rust
use flows::{Message, Outcome, Plan, Registry, Runner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = Registry::new();
    registry.bind("echo", [], |ctx, message| {
        Box::pin(async move {
            ctx.check()?;
            Ok(Outcome::Complete(message))
        })
    })?;
    let plan = Plan::from_json(
        r#"{"id":"demo","entry":"end","nodes":[{"id":"end","kind":"echo"}]}"#,
        &registry,
    )?;
    let runner = Runner::new(plan);
    let output = pollster::block_on(runner.run(Message::new("hello")))?;
    assert_eq!(output.completions()[0].message().payload(), "hello");
    Ok(())
}
```

`Registry::bind` shares a callback across nodes and runs. Declare outgoing
labels such as `["next"]`, or pass `[]` for a terminal node. The callback can
borrow `flow::Context` across await points and capture host resources.
Omit `config` for functions. Only `null` and `{}` are also accepted.
Use `Registry::register` with a `Factory` to validate configuration and
initialize a component for each node, as in the [pipeline example](examples/pipeline.rs).

## Structured definitions

The quick start works with the published packages. The following sections
describe the 0.3 source checkout.

Use `Plan::from_value(graph, &registry)?` for an owned `serde_json::Value`
as in [the document example](examples/document/plan.rs).
`Plan::from_value_with_limits(graph, &registry, limits)?` checks compact JSON
bytes against `max_definition_bytes` before building any component. Both
forms use the same graph and component validation as the text constructors.
Only the text constructors can reject duplicate source keys and count
original whitespace. Both forms preserve array order and sort object keys.

## Execution

The runner assigns logical steps and dispatches results in FIFO order.

- component configuration is validated while building `Plan`;
- components return `Outcome` and never call downstream nodes;
- `Runner` runs one component at a time by default;
- fan-out follows edge definition order;
- every run owns its `Context`, queue, counters, and completions;
- definition bytes, message bytes, graph growth, and execution growth are
  bounded by `Limits`;
- duplicate keys in JSON text and duplicate `(from, route, to)` edges fail before any
  factory runs. A route may reach several targets, and different routes may
  share a target.

## Concurrency and batches

Use `run::Options::new().with_concurrency(2.try_into()?)` to allow two
outstanding calls. The default is one. Widths above `Limits.max_concurrency`
(default 16) fail before any component runs.

- `runner.run_with_options(context, message, options).await?` polls a group
  of ready branches together, up to the width and remaining step budget.
  The group settles before dispatch begins. A slow sibling can delay the
  next group. Synchronous handlers still occupy the calling thread.
- `runner.batch(messages, options)?` returns an ordered stream of independent
  run results. Width applies across messages, with serial branches inside
  each run. Each input starts with an empty business context and its own
  queue, joins and limits. The deadline and cancellation token are shared.
  Up to one window of inputs may already have started when an item fails.
- `runner.batch_with(inputs, options)?` accepts `(Context, Message)` pairs.
  Each item sees only its own business variables. This follows the argument
  order of `run_with` and uses the same ordered window as `batch`. Neither
  method copies business variables into message metadata.

Add `futures-util = "0.3"` to consume the stream. For example, with a
compiled runner and a collection of messages, use the following in an
async function.

```rust
use flows::run::Options;
use futures_util::StreamExt;

let options = Options::new().with_concurrency(2.try_into()?);
let results = runner.batch(messages, options)?.collect::<Vec<_>>().await;
for result in results {
    match result {
        Ok(output) => println!("{} steps", output.steps()),
        Err(error) => eprintln!("{error}"),
    }
}
```

Use `TryStreamExt::try_collect` to stop at the first ordered error or
consume the stream incrementally for large inputs. Dropping it drops
unfinished futures. The runner spawns no background tasks. Cancellation
and deadlines prevent new calls and are checked again before dispatch.
Components must cooperate during long waits. A failed run returns no
partial output. Host effects already performed are never rolled back.

Within a group, the first error in logical step order wins. A group-wide
staging overflow is reported first at the group's initial step. No further
group starts after failure. Use serial execution when host effects require
strict ordering.

## Observation and explanations

In the 0.2 checkout, implement `flows::Observer` and pass a shared instance to
`run::Options::new().with_observer(Arc::new(log))`. Callbacks execute inline.
Keep them short. The observer receives no messages or context values.

- `on_start` runs just before an admitted component call. `on_finish` reports
  its result in actual completion order, before staging or route validation.
  Dropping a future can leave a start without a finish.
- `on_route` runs once per successfully dispatched emission in FIFO step
  order. Its target count is zero for an unhandled route.
- `on_error` reports the final error once per failed run. A component can
  finish successfully and dispatch can still fail. Concurrent peers can
  fail separately. Only the selected error ends the run.
- `Call.step` starts at one. `Call.item` identifies a zero-based batch input.
  Individual runs and rejected batch configurations use `None`.

Use `runner.explain(context, message, options).await` to retain started calls
in logical order, including any admitted peers of a failed branch. The
success type `explain::Report` contains `output` and `steps`. The error type
`explain::Failure` contains the original `error` and `steps` only. A rejected
call has no step in this list. At most `Limits.max_steps` entries are kept,
with one shared name per reached node. Ordinary runs collect no history.
See [the observation example](examples/observe.rs) for the original rule
error under a failed decision node.

## Joins

An ordinary node runs once per incoming message. To run a node once after
both document readers finish, declare its sources explicitly.

```json
{"id":"index","kind":"index","join":["text","tags"]}
```

The list must name all distinct direct predecessors exactly once and have
at least two entries. The component receives an array of payloads in this
order with their common metadata. Each source may contribute once per run,
even when it has several routes. Duplicates, conflicting metadata and
missing inputs after a partial arrival fail with `flows::error::Code::Join` at the
target. For a rejected input, `error.join()` returns `error::Join::Input`
with the upstream node and its step. A partial join returns
`error::Join::Missing` in declaration order. The target's own `step()`
is absent because the join has no invocation for the rejected input.
A skipped join with no arrivals stays inactive. See
[the runnable example](examples/join.rs).

## Routing

`Plan` indexes the targets of each declared route in edge order. Dispatch
looks up a single label and visits only its targets. An undeclared emission
fails in every mode.

| Component result | Default | `"strict": true` |
|---|---|---|
| `Outcome::Complete` | `Completion::Complete` | `Completion::Complete` |
| Declared route with edges | Queue the targets in order | Same |
| Declared route without edges | `Completion::Unhandled` | Must be listed in the node's `unhandled` array |

Use strict mode when a missing edge would silently drop work. For example,
this graph sends matching orders to the `report` component from the
[decision example](examples/decision.rs). An unmatched order returns to the
host with the route name.

```json
{
  "id": "review",
  "entry": "check",
  "strict": true,
  "nodes": [
    {
      "id": "check",
      "kind": "decision",
      "unhandled": ["unmatched"],
      "config": {"rules": {
        "schemaVersion": "1.0",
        "id": "orders",
        "rules": [{
          "id": "large",
          "when": [{"type": "order", "as": "o", "where": "o.amount >= 10000"}],
          "then": []
        }]
      }}
    },
    {"id": "review", "kind": "report", "config": {"label": "manual review"}}
  ],
  "edges": [{"from": "check", "route": "matched", "to": "review"}]
}
```

Omitting `unmatched` from this list fails compilation at `check`. Both modes
reject unknown, duplicate or connected labels in `unhandled`. A terminal
component with no declared routes needs no list.

## Run limits and errors

`Limits.max_message_bytes` measures the serialized `Message`, including its
payload and metadata, before entry and before a component result is queued or
recorded as a completion.

`Limits.max_buffer_bytes` defaults to 32 MiB per run. It counts compact JSON
bytes for queued and admitted inputs, waiting join parts and completions,
including unhandled routes. The runner reserves every fan-out copy before
cloning and releases each input at its turn in dispatch order. A waiting
part occupies a pending slot. The assembled message is checked again.

A concurrent group has a separate staging allowance of up to another
`max_buffer_bytes` for returned messages. A batch can hold up to one run
budget per item in its window. Component allocations, Rust value overhead
and results retained by the caller are outside these limits.

Runtime errors expose structured `node()` and one-based `step()` accessors
when a component, route contract, dispatch, or execution limit fails during a
run. For `decision` compilation and execution failures, `std::error::Error::source`
exposes the underlying `rules::Error` with its rule ID and location. Compilation
errors have a node and no step.

Components receive `flow::Context`. Caller-owned business variables remain in
the root `Context`, while run controls are provided through `run::Options` and
`run::Cancellation`.

`Message`, `Context`, `Route`, `Completion`, and `Output` provide Serde
representations for host-owned transport. Route deserialization keeps the same
non-empty, trimmed-label validation as `Route::new`. The framework preserves
caller metadata and does not persist or deliver messages.

Hosts may use `request`, `tenant`, `trace`, and `idempotency` metadata keys for
their own correlation policy. The runtime treats metadata as opaque and keeps
it on every emitted message. Retry decisions, idempotency records, and
workflow checkpoints remain host responsibilities.

`Output.stats` contains deterministic Flow counters. `steps` counts component
executions, `emits` counts route emissions, and `completions` counts terminal
branches.

`Runner::run_with_options` accepts an optional `run::Options` deadline and
cooperative `run::Cancellation`. The runner checks controls before invoking a
component and before dispatching its result. It lets running work finish.

For long waits, race the host operation against `ctx.cancelled()` and use
`ctx.check()?` to report the node and step. Calling `cancel()` wakes all
waiters on that token. Later calls to `cancelled().await` return immediately.
Dropping a waiter leaves the other waiters active. Without a token the wait
stays pending. A deadline does not wake this future, so apply a timeout to
the host operation separately. See the [cancellation tests](tests/cancellation.rs).

## Decision nodes

Register the default factory with `decision::register(&mut registry)?`.
Each invocation accepts a JSON Fact array. The rule engine computes a complete
decision, including its output limits, before the node chooses `matched` or
`unmatched`. Both routes keep the input metadata.

| Node configuration | Emitted payload |
| --- | --- |
| Omit `config.output` or set it to `"decision"` | Full `rules::Decision` |
| Set `config.output` to `"facts"` | Final Fact array, ready for another decision node |

In the 0.3 source checkout, a full decision includes the ordered `commands`
array. `stats.commands` counts those commands and `stats.selected` counts
matches selected by the rule policy. Use `flows::error::Code` to inspect the
Flow error. A rule failure also exposes the underlying `rules::Error` via
`source()` with its own `rules::error::Code`.

Use `"facts"` only when the next step needs the updated facts alone.
Intermediate events, commands, update records, matches and statistics are
discarded. Keep the full output when a host component needs those records.
The next node receives its own rule execution budget.

For custom functions or limits, register a factory under the same kind
in a fresh registry. The [orders example](examples/orders/main.rs) uses
the source versions of both crates and a rule observer per invocation.

```rust
let factory = decision::Factory::new(compiler).with_observer(|ctx| Audit {
    tenant: ctx.get("tenant").and_then(serde_json::Value::as_str)
        .unwrap_or("guest").to_owned(),
    node: ctx.node_id().to_owned(),
});
registry.register(decision::KIND, factory)?;
```

The factory compiles inline rules once per node. It keeps the compiler's
functions and limits isolated from other registries and bypasses the shared
rule cache. The observer receives synchronous rule callbacks. Its constructor
can read the current tenant, node and step from `flow::Context`.

```bash
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example decision
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example orders
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example document_business
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example events_business
```

## Examples

The `pipeline` example shows the generic integration boundary. A registry
provides a reusable component kind, and the user-defined DAG decides which
configured stages execute.

```bash
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example pipeline
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example document -- 2 invoice-7 req-123 tenant-b
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example events
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example join
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example observe
```

The examples cover separate host-owned use cases:

- [`observe`](examples/observe.rs) traces a price calculation and identifies a nested template error on zero quantity.
- [`orders`](examples/orders/flow.json) processes two tenants in one batch.
- [`document_business`](examples/document_business.rs) shows document stages and metadata passing.
- [`events_business`](examples/events_business.rs) routes tenant events to notify or archive.
  Validation and risk emit final facts. The discount node emits a complete
  decision. Invalid orders exit at validation.
- [`join`](examples/join.rs) combines text and tags for one document, then
  reuses the plan for a batch with separate request IDs.
- `decision` evaluates an inline Rule IR and routes a policy match to a review
  component or an approval component.
- [`events`](examples/events.rs) combines a configured decision factory with
  one function bound to two sinks. It checks both routes and the request ID.
- [`document`](examples/document/main.rs) takes a step count (1–4), document ID,
  request ID and tenant. The command above runs `parse` and `chunk`, then
  completes. Three steps add `embed` and four add `store`. The host builds
  a strict graph with just those nodes. The example records simulated work
  in the payload and forwards the entire metadata map unchanged. Real PDF,
  embedding and storage services belong to the host.

The `controls` example shows immutable run context, per-invocation metadata,
cooperative cancellation, and structured node/step errors.

```bash
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example controls
```

The host owns retries, persistence, external I/O and protocol-specific components.
