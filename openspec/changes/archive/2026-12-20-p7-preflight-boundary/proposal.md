# Change: Define bounded input preflight checks

## Why

Hosts can configure strict limits but currently discover even deterministic
entry failures only after starting an execution. They also cannot inspect the
effective limits held by a compiled Engine or Runner.

## What changes

- Add `Engine::check` for deterministic Fact input validation and
  `Engine::limits` for the effective rule limits.
- Add `Runner::check` for deterministic first-message admission and
  `Runner::limits` for the effective Flow limits.
- Keep dynamic budgets in the runtime. Candidate visits, bindings, fan-out,
  component calls, action output and final output size cannot be predicted
  without executing the plan.
- Add regression tests and document the exact preflight boundary.

## Scope

This change adds read-only checks and accessors. It does not reserve runtime
budget, execute components or evaluate rules.
