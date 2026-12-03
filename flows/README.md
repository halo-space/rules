# flows

`flows` is the orchestration layer for the workspace. It compiles a JSON DAG
once, then runs owned messages through async components by relation label. The
crate depends on `rules`; the decision engine does not depend on this crate.

The M10.1 runtime is intentionally deterministic:

- component configuration is validated while building `Plan`;
- components return `Outcome` and never call downstream nodes;
- `Runner` awaits pending nodes in FIFO order;
- fan-out follows edge definition order;
- every run owns its `Context`, queue, counters, and completions;
- definition bytes, message bytes, graph growth, and execution growth are
  bounded by `Limits`;
- duplicate JSON object keys are rejected before component factories run.

`Limits.max_message_bytes` measures the serialized `Message`, including its
payload and metadata, before entry and before a component result is queued or
recorded as a completion.

Runtime errors expose structured `node()` and one-based `step()` accessors
when a component, route contract, dispatch, or execution limit fails during a
run. The human-readable message still includes the node name.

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
cooperative `run::Cancellation`. Controls are checked before and after each
component; a running component is allowed to finish, but no later node is
dispatched after cancellation or deadline expiry.

Register the built-in `decision` factory to execute inline Rule IR. It accepts a
message payload containing a JSON Fact array and emits `matched` or `unmatched`
with the serialized `rules::Decision` as its new payload.

```bash
RUSTUP_TOOLCHAIN=stable cargo run -p flows --example decision
```

The `pipeline` example shows the generic integration boundary. A registry
provides a reusable component kind, and the user-defined DAG decides which
configured stages execute.

```bash
RUSTUP_TOOLCHAIN=stable cargo run -p flows --example pipeline
RUSTUP_TOOLCHAIN=stable cargo run -p flows --example document
RUSTUP_TOOLCHAIN=stable cargo run -p flows --example events
```

The examples cover separate host-owned use cases:

- `decision` evaluates an inline Rule IR and routes a policy match to a review
  component or an approval component.
- `events` evaluates an incoming order event and routes matched and unmatched
  events to different sinks.
- `document` models PDF parsing, chunking, embedding, and vector storage as
  four caller-owned components. The framework only schedules the stages and
  carries metadata between them.

The `controls` example shows immutable run context, per-invocation metadata,
cooperative cancellation, and structured node/step errors.

```bash
RUSTUP_TOOLCHAIN=stable cargo run -p flows --example controls
```

M10.1 does not provide concurrent branches, implicit joins, retries,
persistence, plugins, hot reload, or protocol-specific components.
