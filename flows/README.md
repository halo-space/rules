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
- graph and execution growth are bounded by `Limits`.

Register the built-in `decision` factory to execute inline Rule IR. It accepts a
message payload containing a JSON Fact array and emits `matched` or `unmatched`
with the serialized `rules::Decision` as its new payload.

```bash
RUSTUP_TOOLCHAIN=stable cargo run -p flows --example decision
```

M10.1 does not provide concurrent branches, implicit joins, retries,
persistence, plugins, hot reload, or protocol-specific components.
