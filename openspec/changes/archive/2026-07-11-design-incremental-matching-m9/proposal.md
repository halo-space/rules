# Change: Define Incremental Matching M9.4

> Historical proposal. The December 2026 decision to retire incremental
> matching supersedes the proposed switch to a persistent matcher.
> Stateless execution continues to use the scan matcher.

## Why

The current matcher is deliberately stateless: every `Engine::execute` builds
one execution-local Memory, scans the compiled rules, materializes all Hits,
applies hit policy, and only then executes actions. This is a sound boundary
for the current API, but it does not define how prior matches change when a
Fact is inserted, updated, or retracted.

Rete and Phreak are implementations of incremental matching semantics, not a
substitute for those semantics. Before introducing network nodes, shared
memories, or a public stateful API, M9.4 must define ownership, Fact lifecycle,
match invalidation, deterministic order, action interaction, and migration
from the current matcher.

The existing `Plan -> Memory -> matcher -> hit policy -> executor` split does
not require an architectural rewrite. The missing boundary is the separation
between immutable network topology and execution-owned network state. Current
Fact vector positions are also unsuitable as persistent identities once Facts
can be removed or replaced.

## What Changes

- Define immutable matching topology as Plan-owned data and all Fact-dependent
  node memories as execution-owned state.
- Define stable internal Fact identity and deterministic insertion order
  independently of vector positions.
- Define `insert`, `update`, and `retract` propagation, including `one`,
  `exists`, and `not` mode behavior.
- Define how partial bindings, ordered quantified witnesses, and pending Hits
  are created, deduplicated, and invalidated.
- Preserve the existing stateless `Engine::from_json(...).execute(...)` API,
  hit policies, Output, strict expression behavior, and action snapshot
  semantics.
- Define a differential-test and benchmark gate before an incremental backend
  can replace the current matcher.
- Evaluate Rete and selected Phreak ideas as internal optimizations only after
  the baseline incremental semantics are correct.

## Impact

- This change first establishes architecture and behavioral requirements. It
  does not yet add a public stateful API or authorize runtime code changes.
- Follow-up implementation must remain internal until stateless parity,
  resource bounds, and benchmark acceptance criteria pass.
- Canonical JSON Rule IR, expression syntax, actions, Output, and Plan Cache
  ownership do not change.
- Final Rust type names for the network, persistent execution handle, and
  pending-match store are intentionally deferred to implementation review.
  `Activation`, `Agenda`, and `Session` are conceptual reference terms here,
  not accepted public API names.
- Flow orchestration, truth maintenance, automatic action refiring, no-loop,
  agenda groups, activation groups, timers, and Phreak segment linking remain
  outside this change.
