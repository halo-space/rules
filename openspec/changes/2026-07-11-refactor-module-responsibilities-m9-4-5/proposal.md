# Change: Refactor Module Responsibilities M9.4.5

## Why

The current implementation is behaviorally stable, but several files combine
multiple ownership boundaries. `compiler.rs`, `expression/eval.rs`,
`runtime/matcher.rs`, and especially `runtime/network.rs` each contain
orchestration, domain logic, optimization state, resource accounting, and
tests. Runtime modules also import Fact validation from `engine`, reversing the
intended dependency direction.

Adding lifecycle propagation or production Network integration before fixing
these boundaries would make the next changes harder to reason about and test.

## What Changes

- Split compiler orchestration, normalization, condition compilation, action
  compilation, and compiler tests.
- Split expression facade/analysis, evaluation, value semantics, built-ins,
  and expression tests.
- Split scan matcher orchestration, lookup optimization, resource accounting,
  and matcher tests.
- Split candidate Network topology, mutable propagation state, snapshot
  settling, and Network tests.
- Split runtime action dispatch, template rendering, binding projection, and
  executor orchestration where each owns a distinct invariant.
- Move Fact validation out of `engine` so runtime code does not depend on the
  public entrypoint module.
- Rename milestone-oriented integration tests to capability-oriented names.
- Clarify documentation ownership and remove implementation duplication from
  the implementation plan.

## Non-Goals

- No public API changes.
- No Rule IR or expression-language behavior changes.
- No matcher algorithm changes.
- No update/retract implementation.
- No production Network backend switch or compatibility backend.
- No new trace/Observer abstraction.

## Impact

This is a behavior-preserving internal refactor. Existing tests, examples,
benchmarks, public API, and `Engine::execute` semantics must remain unchanged.
