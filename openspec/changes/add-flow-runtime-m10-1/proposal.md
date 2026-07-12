## Why

The project needs orchestration for data preparation, model calls, conditional
routing, and result delivery, but those responsibilities do not belong in the
Fact matcher. RuleGo demonstrates that a compiled relation-routed DAG is a
useful outer layer, while the measured candidate Network shows that adding more
scheduling machinery to the matcher would increase complexity without solving
the product workflow.

## What Changes

- Add a separate `flows` crate for JSON-defined DAG orchestration.
- Compile node definitions, typed component configuration, and labelled edges
  into an immutable reusable plan before execution.
- Add an async component contract whose result explicitly emits routes or
  completes a branch; components do not call back into the scheduler.
- Add deterministic sequential routing with bounded work, ordered fan-out, and
  execution-local context.
- Add a built-in `decision` component that invokes `rules::Engine` and routes
  matching and non-matching outputs separately.
- Keep the current `rules` crate, Rule IR, matcher, hit policy, actions, and
  `Engine::execute` behavior unchanged.
- Defer concurrent scheduling, branch aggregation, nested flows, plugins, AOP,
  hot reload, retries, and persistent workflow state.

## Capabilities

### New Capabilities

- `flow-runtime`: Defines compiled DAGs, component construction, relation-based
  routing, execution isolation, resource limits, and the decision adapter.

### Modified Capabilities

- `architecture`: Establishes a crate boundary between orchestration and rule
  matching and preserves the dependency direction from `flows` to `rules`.

## Impact

- The repository becomes a Cargo workspace containing the existing root
  `rules` package and a new `flows` member.
- `flows` depends on `rules`, `serde`, and `serde_json`; the core async contract
  uses `std::future::Future` and does not select an async executor.
- New integration tests and an example cover graph validation, routing,
  fan-out, bounds, context isolation, and `decision` execution.
- Existing uncommitted M9 lifecycle work remains in place and is not refactored
  as part of this change.
