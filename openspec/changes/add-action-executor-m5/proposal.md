# Change: Add Action Executor M5

## Why

The runtime can match rules and apply hit policy, but selected hits do not yet
produce business effects. M5 adds the first action executor so rules can produce
events and update facts.

## What Changes

- Add runtime execution context.
- Add runtime action executor.
- Preserve hit bindings for selected hits.
- Compile `assign`, `event`, and `invoke` action structures.
- Execute `assign` actions against bound facts.
- Execute `event` actions into output events.
- Keep `invoke` accepted by the compiler but not executable until an action
  registry exists.
- Return updated facts and final facts in `Output`.

## Impact

- Condition-only rules become action-producing rules.
- `Engine::execute` now returns `matched`, `events`, `updatedFacts`, and mutated
  `facts`.
- The next change can add action/function registries for `invoke`.
