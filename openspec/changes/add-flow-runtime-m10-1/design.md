## Context

The `rules` package compiles Rule IR into a reusable decision plan and matches
one Fact set per execution. Its candidate Network explores incremental matching
but remains internal because measured cold and mutation costs are not suitable
for production. Product workflows such as Excel ingestion, model invocation,
conditional routing, and export are step orchestration rather than Fact
matching.

RuleGo provides a useful reference for compiling a component graph once and
routing each message only through selected edges. This change borrows that
model without copying callback-driven scheduling, untyped runtime
configuration, automatic concurrency, plugins, or AOP.

Repository constraints require architecture changes to begin with OpenSpec,
keep production files single-purpose, use context-aware names, and avoid early
compatibility aliases.

## Goals / Non-Goals

**Goals:**

- Keep orchestration outside the `rules` package and matcher dependency graph.
- Compile a validated JSON DAG into an immutable plan reusable across runs.
- Let host components perform async work without selecting a runtime executor.
- Route owned messages through labelled edges with deterministic fan-out.
- Bound plan size and execution work without truncating results.
- Prove the boundary by invoking `rules::Engine` through a decision component.

**Non-Goals:**

- Concurrent branch execution or implicit branch aggregation.
- Cyclic graphs, retries, timers, persistence, compensation, or human tasks.
- Dynamic plugins, global registries, AOP, hot reload, or nested plans.
- Excel readers, model clients, protocol integrations, or a visual editor.
- Changes to Rule IR, matching, actions, lifecycle Network, or public rule API.

## Decisions

### 1. Use a workspace crate boundary

The repository root remains the `rules` package and also declares a workspace
containing `flows`. The new crate depends on `rules`; `rules` never imports
`flows`. Separate modules inside `rules` were rejected because they would let
workflow concerns leak into the matcher crate and weaken ownership.

Within `flows`, names use their module context: `Plan`, `Node`, `Edge`,
`Component`, `Factory`, `Context`, `Message`, `Outcome`, and `Runner`. Types do
not repeat `Flow` or `Rule` merely to restate the crate name.

### 2. Separate definition, compilation, and execution

JSON deserializes into private definition types. Compilation validates IDs,
entry ownership, references, reachability, acyclicity, component kinds,
configuration, and edge routes. A successful `Plan` stores component instances
and index-based adjacency and no longer reads raw configuration.

The public construction path is:

```text
JSON -> Definition -> compile with Registry -> Plan -> Runner
```

Invalid plans never reach execution. `Plan` is immutable and shared by
`Runner` through `Arc`.

### 3. Keep configuration typed behind factories

JSON node configuration is necessarily a `serde_json::Value` at the definition
boundary. A registered `Factory` immediately deserializes and validates that
value into its component-specific configuration and constructs a
`Component`. Runtime components therefore do not inspect arbitrary maps.

`Registry` is caller-owned and has no global singleton. Duplicate kinds are an
error. Dynamic library loading is deferred.

### 4. Use an executor-neutral async component contract

`Component::execute` returns a boxed `std::future::Future`; `flows` does not
depend on Tokio or another executor. The future resolves to an explicit
`Outcome`:

```text
Outcome::Emit(Vec<Emission>)
Outcome::Complete(Message)
```

Each emission owns a `Route` and `Message`. Empty emissions are invalid because
they make branch termination ambiguous. A component cannot call the scheduler,
look up downstream nodes, or silently retain completion responsibility.

### 5. Make M10.1 routing deterministic

`Runner` owns a FIFO queue. It awaits one component at a time. Emissions retain
component order; matching outgoing edges retain definition order. Fan-out
clones the owned message for all but one destination. An emission without a
matching outgoing edge becomes a terminal result carrying its route and source
node. `Outcome::Complete` terminates directly.

The graph is a DAG, but fan-out can still multiply work. `Limits` bounds nodes,
edges, pending branches, executed steps, and completed branches. Overflow or a
one-past-limit operation returns an error and no partial `Output`.

Sequential scheduling is deliberately chosen for deterministic semantics and a
small first implementation. The owned message and executor-neutral future keep
later concurrency possible without changing the component contract.

### 6. Isolate every run

Each call creates a fresh `Context`, pending queue, step counter, and completion
collection. `Context` contains caller-provided immutable variables and is never
stored in `Plan` or component factories. Components may hold immutable compiled
configuration or internally synchronized clients, but cannot share run-local
message state through the plan.

### 7. Adapt decisions as one component

The built-in `decision` factory compiles inline Rule IR into a
`rules::Engine`. Its input payload must deserialize as `Vec<rules::Fact>`. It
executes the engine, serializes the resulting `rules::Output` as the outgoing
payload, and emits `matched` when at least one rule matched or `unmatched`
otherwise. Rule compilation and execution errors are wrapped with the current
node ID while retaining their text.

This adapter demonstrates composition without giving `rules` knowledge of
graphs or making workflow routing part of hit policy.

### 8. Split files by ownership

The crate uses Edition 2024 module files and no `mod.rs` files:

```text
flows/src/lib.rs
flows/src/definition.rs
flows/src/component.rs
flows/src/registry.rs
flows/src/compile.rs
flows/src/plan.rs
flows/src/context.rs
flows/src/message.rs
flows/src/outcome.rs
flows/src/run.rs
flows/src/limits.rs
flows/src/error.rs
flows/src/decision.rs
```

Tests live in integration test files grouped by behavior. No production file
owns unrelated tests or an independent subsystem.

## Risks / Trade-offs

- **Sequential async execution does not reduce wall-clock time for fan-out.**
  -> Preserve owned messages and executor-neutral futures, then add explicit
  concurrency only with measured workloads and defined cancellation semantics.
- **JSON configuration begins untyped.** -> Confine `Value` to definitions and
  require factories to produce fully constructed components during compile.
- **A fan-out DAG can expand exponentially.** -> Enforce pending, step, and
  completion limits with overflow-safe checks before state growth.
- **A component can declare routes it never emits or emit an undeclared route.**
  -> Validate edges against declarations at compile time and outcomes against
  declarations at runtime.
- **Inline Rule IR duplicates plans between flow compilations.** -> Accept this
  for M10.1; a caller-owned decision cache or referenced definitions can be a
  later capability without changing routing semantics.

## Migration Plan

1. Add and strictly validate this OpenSpec change.
2. Add the workspace member without moving or renaming the root package.
3. Implement and test the new crate independently.
4. Add a complete decision-routing example and architecture documentation.
5. Run workspace formatting, Clippy, tests, docs, and strict OpenSpec
   validation. Removing the workspace member rolls back the change without
   migrating `rules` callers.

## Open Questions

No open question blocks M10.1. Concurrency, aggregation, external definition
references, and hot replacement require separate measured changes.
