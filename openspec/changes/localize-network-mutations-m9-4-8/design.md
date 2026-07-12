## Context

The candidate Network currently owns stable Fact handles, ordered evaluation
records, quantified frontiers, reverse dependencies, and transactional limits.
Correctness is differential-tested against the scan matcher. M9.4.7 shows that
the implementation is nevertheless slower than full scan recomputation because
each insert clones all state and update/retract call `rebuild()`, which clears
all derived records and replays every live handle.

The production matcher must remain unchanged until a candidate is both correct
and measurably suitable. This slice improves the internal lifecycle model
without introducing Phreak scheduling, a public stateful API, or backend
selection.

## Goals / Non-Goals

**Goals:**

- Preserve unaffected rule-path state across lifecycle mutations.
- Remove whole-State cloning from insert, update, and retract transactions.
- Build cold state once from a validated Fact batch.
- Bound propagation work with the existing candidate-visit limit.
- Preserve exact rollback, stable identity, ordering, strict errors,
  cardinality semantics, and live-state limits.
- Separate lifecycle, propagation, storage, and snapshot responsibilities.
- Produce measurements that determine the next optimization or production gate.

**Non-Goals:**

- Production matcher replacement in this change.
- Public insert/update/retract APIs.
- Shared cross-rule nodes, persistent Join indexes, or Phreak segments.
- Action refiring, Agenda behavior, truth maintenance, or flow orchestration.
- A permanent scan/Network backend option.

## Decisions

### 1. Recompute affected rule paths, not the complete Network

Immutable topology already maps every Fact type to ordered rule path entries.
For a lifecycle change, the affected set is the source-ordered unique set of
paths containing the Fact type. Only evaluation, frontier, Alpha cache, and
dependency records belonging to those paths are replaced. A Fact type absent
from topology changes Memory without touching derived state.

This is intentionally rule-path recomputation rather than tuple-level Phreak
scheduling. It removes the measured global replay while preserving a clear
place for later persistent Join indexes. Fine-grained prefix invalidation is
deferred until measurements show that affected-path work is still dominant.

### 2. Move old derived state into a transaction checkpoint

Before mutating Memory, State removes affected-path records from the live maps
and moves them into a `Derived` checkpoint. It does not clone their keys,
errors, prefixes, or dependency sets. New affected records are built against
the tentative Memory state.

On success, the old checkpoint is dropped. On failure, newly built affected
records are discarded, the old records are moved back, and Memory plus the
external identity map are restored exactly. Unaffected records never leave the
live state.

### 3. Use explicit Memory undo values

Memory returns an owned prior slot for update and retract, including Fact and
revision. Insert rollback removes the just-appended slot so a failed insert
does not consume a handle or ordinal. Retract restoration reinserts the handle
into its Fact-type index in handle order. Mutually exclusive undo data is held
in an enum rather than correlated optional fields.

Rollback methods return typed errors if an internal invariant is violated; no
production path uses `unwrap` or `expect`.

### 4. Add one-pass bulk load

`State::load` validates the Fact count, every Fact shape, and duplicate external
identities, then indexes all Facts in input order and builds every path once.
The benchmark harness uses this path. Sequential `insert` remains available to
lifecycle tests and future stateful work, but cold construction no longer pays
one transaction per Fact.

### 5. Keep existing propagation semantics within each selected path

An affected path is seeded and replayed in pattern order using only candidate
handles for that path's Fact types. Existing ordered `one`, `exists`, and `not`
logic remains the semantic implementation. Rebuilding a complete selected path
also avoids unstable quantified cursors after retract and guarantees that an
updated earlier candidate regains canonical error and witness precedence.

Paths are rebuilt in rule source order. Evaluation results, including strict
errors, remain cached and snapshot materialization reports the first reachable
error in the existing canonical order.

### 6. Charge propagation candidate visits

The budget module owns a `Visits` counter. Every candidate considered by path
propagation consumes one unit, including candidates whose evaluation record is
already cached. Bulk load and one lifecycle operation share one counter across
all paths they rebuild. Exceeding the limit aborts the operation and invokes
exact rollback.

Snapshot keeps its independent execution/materialization budget. Live
evaluation, frontier, and dependency limits continue to describe retained
state, not cumulative work.

### 7. Split modules by responsibility

- `state.rs`: State data and derived-record ownership.
- `mutation.rs`: bulk load and transactional insert/update/retract.
- `propagation.rs`: selected-path seeding and ordered candidate traversal.
- `dependencies.rs`: reverse-link accounting and path extraction.
- `snapshot.rs`: deterministic Hit materialization and policy.
- `budget.rs`: binding and candidate-work accounting.

No compatibility wrapper retains `rebuild()` or whole-State checkpoints.

### 8. Measure unrelated and affected scaling separately

Existing cold and single-rule mutation scenarios remain. An additional
mutation scenario holds the affected user/order path size constant while
increasing unrelated Fact count. This detects accidental iteration over all live
handles. Results are documented before deciding on persistent Join indexes or a
production switch.

## Risks / Trade-offs

- **A path containing many candidates is still rescanned.** -> Measure first;
  add path-local Join indexes only if affected-path recomputation remains slower
  than the production scan baseline.
- **Moving records still visits derived map entries.** -> It avoids deep clones
  and expression data copies; per-path containers can follow if map partitioning
  becomes measurable.
- **Tentative Memory mutation exists briefly before rollback.** -> State is
  exclusively borrowed for the entire operation, and no snapshot or caller can
  observe the intermediate state.
- **Propagation and snapshot each account candidate work.** -> They are separate
  operations with separate limits; documentation names both boundaries.

## Migration Plan

1. Strictly validate this change.
2. Add exact Memory undo operations and affected-path topology lookup.
3. Split State mutation and propagation responsibilities.
4. Replace `rebuild()` and whole-State clones with path transactions.
5. Add bulk load and switch only the hidden benchmark harness to it.
6. Extend differential, rollback, budget, and unaffected-path tests.
7. Re-run and document Criterion baselines.
8. Keep `Engine::execute` on scan unless a later OpenSpec accepts production
   replacement and removes the scan matcher.

## Open Questions

No question blocks M9.4.8. Persistent Join lookup shape and production switch
criteria depend on the new measurements.
