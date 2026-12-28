# flows

`flows` is the orchestration layer for the workspace. It compiles a JSON DAG
once, then runs owned messages through async components by relation label. It
depends on `halo-rules` 0.18.0. The graph reader rejects duplicate keys
after JSON unescaping. For example, a second `qty` in the first node's
configuration returns `InvalidJson` at `nodes[0].config.qty` before any factory
runs. The message includes the second key's original line and column.

See the [workspace documentation](https://github.com/halo-space/rules/blob/main/docs/README.md) for current contracts, migration notes and historical designs.

## Quick start

The package is `halo-flows`. Import it as `flows`. Version 0.16.0 builds a
runner directly from a graph and a registry. See the [crates.io example](#from-cratesio)
for the published dependency.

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
use flows::{Message, Outcome, Registry, Runner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = Registry::new();
    registry.bind("echo", [], |ctx, message| {
        Box::pin(async move {
            ctx.check()?;
            Ok(Outcome::Complete(message))
        })
    })?;
    let runner = Runner::build(
        r#"{"id":"demo","entry":"end","nodes":[{"id":"end","kind":"echo"}]}"#,
        &registry,
    )?;
    let output = pollster::block_on(runner.run(Message::new("hello")))?;
    assert_eq!(output.completions()[0].message().payload(), "hello");
    Ok(())
}
```

`Registry::bind` shares a callback across nodes and runs. Declare outgoing
labels such as `["next"]`, or pass `[]` for a terminal node. The callback can
borrow `flow::Node` across await points and capture host resources.
Omit `config` for shared handlers. Only `null` and `{}` are also accepted.
For a configured component, call `registry.register("stage", Stage::new)?`
with a constructor `fn(&serde_json::Value) -> Result<Stage, flows::Error>`.
The [pipeline example](examples/pipeline.rs) implements `Component` on `Stage`.
A capturing closure works too. Implement `Factory` to control shared ownership
or return different component types for different configurations.

### From crates.io

```toml
[dependencies]
flows = { package = "halo-flows", version = "=0.16.0" }
pollster = "0.4"
```

### Run from crates.io

Save this as `src/main.rs` and run `cargo run` with the dependency above.

```rust
use flows::{Message, Outcome, Registry, Runner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut registry = Registry::new();
    registry.bind("echo", [], |ctx, message| {
        Box::pin(async move {
            ctx.check()?;
            Ok(Outcome::Complete(message))
        })
    })?;
    let runner = Runner::build(
        r#"{"id":"demo","entry":"end","nodes":[{"id":"end","kind":"echo"}]}"#,
        &registry,
    )?;
    let output = pollster::block_on(runner.run(Message::new("hello")))?;
    assert_eq!(output.completions()[0].message().payload(), "hello");
    Ok(())
}
```

## Structured definitions

Use `Runner::build(graph, &registry)?` for an owned `serde_json::Value`
as in [the document example](examples/document/plan.rs).
`Runner::build_with(graph, &registry, limits)?` checks compact JSON
bytes against `limits.compile.max_definition_bytes` before building any component. Both
forms use the same graph and component validation as the text constructors.
Only text input preserves duplicate source keys and original whitespace.
`&str` and `&String` are borrowed during construction.
The runner checks the raw UTF-8 length before parsing or copying the document.
The graph stays usable after the caller drops the text. Both forms preserve
array order and sort object keys.

The graph and each entry in `nodes` and `edges` must be JSON objects. Use
`{"id":"read","kind":"file"}` for a node. A positional array such as
`["read","file"]` fails at that node's index before any factory runs.
`join` and `unhandled` remain lists. Each factory defines which values it
accepts in `config`, including arrays for components that support them.

## Limits

```rust
let mut limits = flows::Limits::default();
limits.compile.max_nodes = 64;
limits.run.max_steps = 500;
limits.run.max_vars_bytes = 256 * 1024;
limits.run.max_concurrency = 4;

let runner = flows::Runner::build_with(graph, &registry, limits)?;
assert_eq!(runner.limits(), limits.run);
```

`compile` bounds definition bytes, nodes and edges before component creation.
`run` bounds message and variable bytes separately, as well as buffering,
pending branches, concurrency, steps and completions. Request options select
a width within the configured ceiling.
A decision node uses its own `rules::Compiler` for rule limits.

## Static inspection

Use `inspect::graph` to check a definition without constructing components.
Run `cargo run -p halo-flows --example inspect` to print the [order graph](examples/inspect.rs).

```rust,ignore
use flows::inspect;

inspect::graph(&source, None)?;
let graph = inspect::graph_with(&source, &registry, limits.compile)?;
let preview = serde_json::to_string_pretty(&graph)?;
```

Pass text or an owned JSON value. `inspect::graph(input, &registry)?` uses
the default compile limits. Both calls share graph validation with
`Runner::build`, including joins, cycles, reachability and explicit exit
conflicts. Discard the result for validation alone.

| Node status | What was checked |
|---|---|
| `unchecked` | Without a registry, only the definition and wiring are checked. |
| `deferred` | The factory is registered. Building it will check configuration and declared routes, including inline decisions. |
| `checked` | A `bind` handler accepts the configuration, edge labels, explicit exits and strict coverage. |

The preview keeps node, edge, join and `unhandled` order. Only checked nodes
include `routes` and `exits` in handler order. Exits include every route
without a target. A checked terminal has two empty arrays. The preview
borrows fixed labels from the registry and omits `config`. Serialize it before
releasing the registry if the view needs to outlive it.

Inspection calls no factories, handlers or rule functions. A deferred node
can still fail at build time. Actual paths and completions depend on runtime
messages. Use `Runner::check` to preflight an input on a built runner.

## Execution

`Runner::build` and `Runner::build_with` check graph structure, limits and
joins, then preflight every `unhandled` list before looking up component kinds.
In either routing mode, empty or untrimmed labels, duplicates within a node
and conflicts with its outgoing edges fail before any factory runs. The first
error follows node order and then list order, for example
`nodes[1].unhandled[2]`. An incoming edge can use the same label.
If a kind is missing, the first such node in the `nodes` array gets
`UnknownComponent` and no factory runs.

Once all kinds resolve, the compiler calls each node's factory in declaration
order, even when multiple nodes use the same kind. It checks each component's
routes before building the next node. A factory may choose its routes from
the configuration. Fixed handlers expose their routes during inspection too.
A configuration or route error stops further construction. Earlier factory
calls are not rolled back.

`error.path()` and `error.info().path()` identify the
original definition field, such as `edges[2].route` or `nodes[1].join[0]`.
An invalid rank in an inline rule points to `nodes[1].config.rules.rules[0].rank`.
Its nested rule error keeps `rules[0].rank`. At execution time, a
[decision input error](#decision-nodes) can point into the current message
instead. Other execution errors omit `path` from the Flow snapshot.

The runner assigns logical steps and dispatches results in FIFO order.

- `runner.id()` reads the graph id. Clones share the graph and components even after the registry is dropped;
- components return `Outcome` and never call downstream nodes;
- `Runner` runs one component at a time by default;
- fan-out follows edge definition order;
- every run owns its `Vars`, queue, counters, and completions;
- definition bytes, message bytes, graph growth, and execution growth are
  bounded by `Limits`;
- duplicate keys in JSON text and duplicate `(from, route, to)` edges fail before any
  factory runs. A route may reach several targets, and different routes may
  share a target.

### Inputs

Pass a `Message` to use empty variables or `(Vars, Message)` to supply
business variables. `runner.run(input).await?` uses default controls.
`runner.run_with(input, options).await?` and `runner.explain(input, options).await?`
accept the same input. `Options` only controls execution.

To check variables and a message before handing off ownership, borrow both
parts. The synchronous check leaves them available on success and failure.

```rust
runner.check((&vars, &message))?;
let output = runner.run((vars, message)).await?;
```

If you already have a `run::Input` or a `(Vars, Message)` pair, use
`runner.check(&input)?`. A plain `runner.check(&message)?` uses empty
variables. These forms borrow through `run::View` without cloning JSON.

## Concurrency and batches

Use `run::Options::new().with_concurrency(2.try_into()?)` to allow two
outstanding calls. The default is one. Widths above `limits.run.max_concurrency`
(default 16) fail before any component runs.

- `runner.run_with(input, options).await?` polls a group
  of ready branches together, up to the width and remaining step budget.
  The group settles before dispatch begins. A slow sibling can delay the
  next group. Synchronous handlers still occupy the calling thread.
- `runner.batch(inputs, options)?` returns an ordered stream of independent
  results. Width applies across items, with serial branches inside each item.
  A batch can contain messages or `(Vars, Message)` pairs. For a mixed batch,
  convert each item to `run::Input`. For an empty source, specify an item type
  such as `std::iter::empty::<Message>()`. Variables stay local to each item
  and never enter message metadata. Items share the deadline and cancellation
  token. The runner checks each input as it pulls it, releasing a rejected
  input before requesting another. Other items in the window can still run.
- `runner.check_batch(&inputs)` borrows a collection of messages, `run::Input`
  values or `(Vars, Message)` pairs. The stream checks
  one item per request, with the same error order as `runner.check`. An error
  belongs to one item. You can keep polling or stop without pulling the next
  item. Passing an owned source still works. The stream converts each requested
  item once and calls no components.

Add `futures-util = "0.3"` to consume the stream. To stop preflight at
the first error and then execute the original collection, use this in an
async function.

```rust
use flows::run::Options;
use futures_util::{StreamExt, TryStreamExt};

runner.check_batch(&inputs).try_collect::<()>().await?;
let results = runner.batch(inputs, Options::new())?.collect::<Vec<_>>().await;
```

Use `.collect::<Vec<_>>()` on the check stream for every result. Separate
variables and messages can be zipped as `vars.iter().zip(&messages)`.
Use `run::View` items to mix borrowed forms. Execution repeats admission
on its actual inputs even after a successful check.

To run a batch directly with a concurrency limit, use the following.

```rust
use flows::run::Options;
use futures_util::StreamExt;

let options = Options::new().with_concurrency(2.try_into()?);
let results = runner.batch(messages, options)?.collect::<Vec<_>>().await;
for result in results {
    match result {
        Ok(output) => println!("{} steps", output.stats().steps),
        Err(error) => eprintln!("{error}"),
    }
}
```

Use `TryStreamExt::try_collect` to stop at the first ordered error or
consume the stream incrementally for large inputs. Dropping it drops
unfinished futures. The runner never spawns component tasks. Cancellation
and deadlines wake suspended calls, prevent new calls and are checked again
before dispatch. A failed run returns no partial output. Host effects already
performed are never rolled back. See [deadlines and cancellation](#deadlines-and-cancellation).

Within a group, the first error in logical step order wins. A group-wide
staging overflow takes priority at the group's first node and step. The
runner settles admitted calls without dispatching their replies or starting
another group. Use serial execution when host effects require strict ordering.

## Observation and explanations

Read `output.stats()` for step, emission and completion totals. For live
notifications, implement `flows::Observer` and pass a shared instance to
`run::Options::new().with_observer(Arc::new(log))`. Callbacks execute inline.
Keep them short. The observer receives no messages or context values.

- `on_start` runs just before an admitted component call. `on_finish` reports
  its result in actual completion order, before staging or route validation.
  An interrupted wait finishes with the control error. A caller dropping the
  entire run can leave a start without a finish.
- `on_route` runs once per successfully dispatched emission in FIFO step
  order. Its target count is zero for an unhandled route.
- `on_error` reports the final error once per failed run. A component can
  finish successfully and dispatch can still fail. Concurrent peers can
  fail separately. Only the selected error ends the run.
- `Call.step` starts at one. `Call.item` identifies a zero-based batch input.
  Individual runs and rejected batch configurations use `None`.

Use `runner.explain((vars, message), options).await` to retain started calls
in logical order, including any admitted peers of a failed branch. The
success type `explain::Report` contains `output` and `steps`. The error type
`explain::Failure` contains the original `error` and `steps` only. A rejected
call has no step in this list. At most `limits.run.max_steps` entries are kept,
with node names shared across reports from the same plan. Pass an observer
in `options` to get callbacks during this run. Use `report.output` directly
to avoid invoking components twice. Ordinary runs collect no history.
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

The compiled plan indexes the targets of each declared route in edge order. Dispatch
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

`runner.check` and `runner.check_batch` check one pending slot, payload
depth, metadata depth, message bytes, buffer bytes, variable depths and
variable map bytes, in that order. A message can fit its own byte limit and
still exceed the buffer. Execution repeats admission on the actual input.
Neither preflight checks run options or component-specific input formats.

The payload and **each metadata value** may contain up to 127 nested arrays
or objects. Scalars add no levels. Empty containers count. The message
envelope and the metadata key map do not count toward depth. A join adds
one array level to its deepest payload and keeps the original metadata.
For example, a payload of depth 127 can enter a component, but cannot be
wrapped in a join array. An excessive value fails with `ResourceLimitExceeded`.

The runner checks depth before measuring `limits.run.max_message_bytes`
on the complete serialized message, including metadata. This applies at
entry, during concurrent staging, before fan-out or completion, and after
assembling a join. Parsers may have their own limits on the full envelope.

An unchanged message and its clones can reuse a successful measurement.
Each runner still applies its own limits. Staging counts every returned
message and the buffer charges every routed copy. Rebuilding a message,
decoding it or assembling a join requires a fresh measurement.

Each value in `Vars` has its own 127-level limit. The variable map and
its envelope add no levels. After reserving the initial message, the runner
checks all variable depths, then the size of the map. Both checks precede
cancellation and component calls. Failures report `variable depth` or
`variable bytes` at the entry node and step 1.

`limits.run.max_vars_bytes` defaults to **1 MiB per input**. An empty map
costs zero. For other maps, count the compact UTF-8 JSON of `vars.values()`,
including keys, escapes and delimiters. For example, `{"k":1}` costs 7 bytes.
The outer `variables` envelope is excluded. Setting the limit to zero rejects
all nonempty maps. Every branch borrows the same variables. Admission counts
them once, separately from messages, staging and buffers.

Bound incoming bytes and key counts in the host before constructing `Vars`.
The runner receives an already allocated map. Control upstream buffering,
window width and simultaneous runs to limit heap use. Encoded bytes do not
measure Rust allocation overhead or process memory.

Dropping a `Message` or `Vars` safely releases unchecked values, including
unread batch items. Avoid cloning,
formatting or serializing untrusted values before checking their depth.
After `Message::into_parts()` the caller owns and disposes of both raw parts.

`limits.run.max_buffer_bytes` defaults to 32 MiB per run. It counts compact JSON
bytes for queued and admitted inputs, waiting join parts and completions,
including unhandled routes. The runner reserves every fan-out copy before
cloning and releases each input at its turn in dispatch order. A waiting
part occupies a pending slot. The assembled message is checked again.

A concurrent group has a separate staging allowance of up to another
`max_buffer_bytes` for returned messages. Each valid reply counts once. An
invalid message rejects its entire `Emit` list, including the valid prefix.
The `staged bytes` diagnostic reports the full sum of valid replies, even
when the group exceeds its limit early. An exact fit still goes through
the separate dispatch checks. A batch can hold up to one run budget per item
in its window. Component allocations, Rust value overhead
and results retained by the caller are outside these limits.

`limits.run.max_output_bytes` independently caps each
returned `Output` at 32 MiB by default. It covers the complete compact UTF-8
JSON, including the flow ID, stats, punctuation, node names, unhandled route
labels and messages. Set this field when building the runner. Input checks
cannot predict how many records components will produce.

A completion that exceeds this budget fails at its node and step, after the
usual count and message checks. If only the final envelope exceeds the limit,
the error path is `$` and no node or step is set. Both cases report
`ResourceLimitExceeded` for `output bytes`. No partial output is returned.
Each batch item has its own allowance. Hosts still bound component allocations,
retained results and transport encoding.

Runtime errors expose structured `node()` and one-based `step()` accessors
when a component, route contract, dispatch, or execution limit fails during a
run. For `decision` compilation and execution failures, `std::error::Error::source`
exposes the underlying `rules::Error` with its rule ID and location. Compilation
errors have a node and no step.

Decode `error.info()` snapshots as `flows::error::Info`. The snapshot, its
nested rule `source`, `source.location` and join records reject unknown fields
and positional arrays. A `missing` join still carries an ordered array of names
in `data`. Older snapshots may omit `path`. Keep host metadata in an outer
object and upgrade readers before sending new fields.

Import `flows::flow::{Node, BoxFuture}` when implementing `Component`.
Read the invocation identity with `ctx.id()` and `ctx.step()`. For business
variables, use `ctx.vars().get("tenant")` or `ctx.vars().values()`.
The host supplies controls through `run::Options` and `run::Cancellation`.

`Message`, `Vars`, `Route`, `Completion`, `Stats`, and `Output` provide Serde
representations for host-owned transport. Route deserialization keeps the same
non-empty, trimmed-label validation as `Route::new`. The framework preserves
caller metadata and does not persist or deliver messages.

Use `rules::json::encode(&record, max_bytes)?` before
sending a full record. Include host wrappers in `record`. The returned bytes
fit the requested byte limit and the default JSON decoder's 127-container
limit. A message leaves 126 levels for its payload, an output leaves 123,
and each additional wrapper takes one more. Local message limits stay the
same. See [wire](examples/wire.rs).

Deserialize the original JSON directly into the target type.
A message requires exactly two fields in either order,
as in `{"payload":[1,{}],"metadata":{"tenant":"a"}}`. Positional messages
such as `[1,{}]` and extra fields such as `meta` or `bytes` are rejected.
A payload can be any JSON value, including `null`. Metadata must be an
object and may contain arbitrary JSON values. These rules also apply to
messages inside completions and outputs.

`Output` and `Stats` require named objects with exactly
the fields shown below. Input fields may arrive in any order. Positional
arrays, repeated names and unknown fields are rejected. The same rules
apply to a standalone `Stats` object.

```json
{"id":"job","stats":{"steps":1,"emits":0,"completions":1},"completions":[{"type":"complete","node":"end","message":{"payload":1,"metadata":{}}}]}
```

`stats.completions` is a count. The outer `completions` is an ordered array.
Keep transport extensions in a host wrapper. Business keys inside the
payload or metadata remain unrestricted.

A `Completion` is a named object, including when read from
`Output.completions`. Fields may arrive in any order. The following objects
show the required fields in output order.

```json
[
  {"type":"complete","node":"end","message":{"payload":1,"metadata":{}}},
  {"type":"unhandled","node":"check","route":"retry","message":{"payload":2,"metadata":{}}}
]
```

Positional records, repeated names and extra fields are rejected. Only
`unhandled` accepts a `route`, and it must be a nonempty, trimmed string.
Business fields named `route` or `type` inside the message remain valid.

A `Vars` record requires exactly one field named `variables`. Use
`{"variables":{"tenant":"a","tags":[1,2]}}` or `{"variables":{}}` for an
empty map. Positional arrays and extra fields beside `variables` are rejected.
Inside the map, any variable name is allowed, including `variables` itself.
Each value can be any JSON type. The two enclosing objects count toward
transport depth. Local admission checks each value's depth and charges only
the compact nonempty map against `max_vars_bytes`.

Payloads, metadata and variables preserve literal keys such as
`"$serde_json::private::Number"` even with `serde_json/arbitrary_precision`.
Duplicate business keys fail after unescaping. Both completion variants
preserve the message and its numeric precision regardless of tag order.

Hosts may use `request`, `tenant`, `trace`, and `idempotency` metadata keys for
their own correlation policy. The runtime treats metadata as opaque and keeps
it on every emitted message. Retry decisions, idempotency records, and
workflow checkpoints remain host responsibilities.

`output.stats()` contains deterministic Flow counters. `steps` counts component
executions, `emits` counts route emissions, and `completions` counts terminal
branches.

## Deadlines and cancellation

`run_with`, `explain` and `batch` wake suspended calls
even if the component never registers a waker. The 0.14.0 runner
only checks at call and dispatch boundaries. Both controls are optional.

- `Options::with_deadline(at)` uses one absolute `std::time::Instant` across
  branches and batch items. On expiry the next poll drops suspended calls
  and reports `DeadlineExceeded`. A deadline never cancels a shared token.
- `Options::with_cancellation(token)` listens for explicit `token.cancel()`.
  Components awaiting `ctx.cancelled()` can return cooperatively in the wake
  poll. Still-pending calls are dropped with `Cancelled`. If both signals
  are visible at a check, cancellation wins. Use `ctx.check()?` between
  chunks of synchronous work.
- Within a group, staging overflow still wins. When expiry blocks dispatch,
  the first failed reply in logical order identifies the failing node and step.
  Already completed batch items keep their positions and results.

A suspended timed call uses `futures-timer` with a shared native timer thread.
Keep polling the runner or batch stream on the host executor. No timer can
interrupt blocking code inside a poll. Make component futures safe to drop.
The host owns per-operation I/O timeouts, detached tasks, limits across
requests and reconciliation of external effects. See the [timeout example](examples/timeout.rs)
and [control tests](tests/scheduling/deadline.rs).

## Decision nodes

Register the default factory with `decision::register(&mut registry)?`.
Pass a JSON array of objects with exactly three named fields. Use strings
for `type` and `id` and an object for `data`. The node uses
`rules::Fact::try_from` to move each record out of the payload. Positional
records are rejected. Arrays inside `data` are valid.
The rule engine computes a complete decision, including its output limits,
before the node chooses `matched` or `unmatched`. Both routes keep the input
metadata.

Use `error.path()` or `error.info().path()` to locate an input failure.
Indices start at zero in the payload received by the failing node, even if
an earlier component transformed the message. The execution step starts at
one. A missing `id` on the second Fact reports `payload[1].id`. An extra
key named `bad.key` reports `payload[1]["bad.key"]`.

Malformed records return `InvalidMessage` without a rule cause. The engine
checks empty identities, duplicate IDs within a type, the shape of `data`
and input limits. Those failures retain `ComponentExecution` and the
original rule cause. For a duplicate second Fact the Flow path is
`payload[1].id` and `source.path` is `facts[1].id`. A failing rule
expression keeps its own source path without a Flow input path.

| Node configuration | Emitted payload |
| --- | --- |
| Omit `config.output` or set it to `"decision"` | Full `rules::Decision` |
| Set `config.output` to `"facts"` | Final Fact array, ready for another decision node |

A full decision includes the ordered `commands`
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
    tenant: ctx.vars().get("tenant").and_then(serde_json::Value::as_str)
        .unwrap_or("guest").to_owned(),
    node: ctx.id().to_owned(),
});
registry.register(decision::KIND, factory)?;
```

The factory compiles inline rules once per node. It keeps the compiler's
functions and limits isolated from other registries and bypasses the shared
rule cache. The observer receives synchronous rule callbacks. Its constructor
can read the current tenant, node and step from `flow::Node`.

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
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example wire
```

The examples cover separate host-owned use cases:

- [`wire`](examples/wire.rs) sends a wrapped output only when the full JSON document fits.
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
cooperative cancellation, and structured node/step errors. The `timeout`
example uses Tokio in the host to distinguish a shorter I/O timeout from a
shorter Flow deadline.

```bash
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example controls
RUSTUP_TOOLCHAIN=stable cargo run -p halo-flows --example timeout
```

The host owns retries, persistence, external I/O and protocol-specific components.
