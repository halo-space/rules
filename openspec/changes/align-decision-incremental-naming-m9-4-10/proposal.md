## Why

The public `Output` name describes transport shape rather than the rule
engine's business result. Internal `Network` and `Topology` names also imply a
shared Rete/Drools node network that this project does not implement. The
current candidate is a path-local incremental matcher, and its names should not
drive the public domain model or suggest a borrowed architecture.

## What Changes

- Replace public `Output` with `Decision` across Engine execution, one-shot
  evaluation, examples, tests, documentation, and the flow decision adapter.
- Rename the internal `runtime/network` module to `runtime/incremental` and its
  immutable Fact-type/path lookup owner to the local name `Index`.
- Rename the hidden Criterion wrapper from `Topology` to `Lifecycle` and use
  `incremental` in benchmark scenario names.
- Remove `network` from public Limits field names and resource diagnostics.
- Keep JSON serialization, matching, action, policy, error, ordering, resource,
  and benchmark behavior unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `engine`: Successful execution returns the business-facing `Decision` type.
- `architecture`: The test-only stateful candidate uses incremental/path/index
  terminology and does not expose a Network or Topology concept.
- `resource-limits`: Incremental state limits use context-local field and
  diagnostic names.
- `performance`: Lifecycle benchmark identifiers use incremental terminology.

## Impact

- This is an intentional early-design API rename with no compatibility alias.
- `Engine::execute`, `evaluate`, and `evaluate_with_limits` retain their
  behavior and serialized result shape while returning `Decision`.
- The `flows` crate keeps its own flow-run `Output`; only its serialized rules
  result changes Rust type name from `rules::Output` to `rules::Decision`.
- No public stateful `Runtime` API, matcher switch, Join optimization, Phreak
  behavior, or flow capability is added.
