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
- definition bytes, graph growth, and execution growth are bounded by `Limits`;
- duplicate JSON object keys are rejected before component factories run.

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
```

The `controls` example shows immutable run context, per-invocation metadata,
cooperative cancellation, and structured node/step errors.

```bash
RUSTUP_TOOLCHAIN=stable cargo run -p flows --example controls
```

M10.1 does not provide concurrent branches, implicit joins, retries,
persistence, plugins, hot reload, or protocol-specific components.
