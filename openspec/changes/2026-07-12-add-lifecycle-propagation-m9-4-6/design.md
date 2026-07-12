# Design: Internal Lifecycle Propagation M9.4.6

## 1. Runtime-Owned Fact Lifecycle

The Network runtime owns an identity index from `(type, id)` to a stable
`FactHandle`. Each live handle stores the current Fact, insertion ordinal, and
revision. `update` requires an existing identity, preserves the handle and
ordinal, replaces only data, and increments revision. `retract` removes the
identity mapping and makes the handle unavailable to new derivations.

## 2. Dependency Invalidation

Every stored candidate evaluation and quantified frontier is registered in a
reverse index by each FactHandle it reads. Memory owns the current revision. A
lifecycle mutation first finds and removes all stored records depending on the
changed handle, then advances the revision and deterministically settles live
Facts again. Prefixes and terminal Hits are derived during snapshot rather than
stored, so they cannot survive from an old revision. Unrelated Facts retain
their handles, ordinals, and revisions.

Stale records are never returned by snapshot, even if physical storage cleanup
is deferred until the mutation completes. No stale record may be selected by
hit policy or reach action execution.

## 3. Frontier Rewind

When an `exists` witness is updated or retracted, its frontier rewinds to the
earliest candidate that may now differ and resumes in insertion order. When a
`not` witness is removed or stops matching, the frontier resumes after the
last known false candidate; when a new witness appears, downstream output is
invalidated immediately. A strict error remains ordered by candidate and is
recomputed when the earlier dependency changes.

## 4. Mutation Ordering

Each operation follows this order:

1. validate identity and operation preconditions;
2. invalidate old revision-derived state;
3. apply the Memory mutation;
4. propagate only eligible paths;
5. settle affected prefixes in canonical rule/pattern/ordinal order;
6. expose the current Hit set to the existing policy layer.

Failed operations leave the previous runtime state unchanged.

## 5. Differential Verification

`ScanOracle` applies the same lifecycle operation and fully recomputes the
stateless snapshot after every operation. Tests compare logical Hits, binding
identity, order, strict errors, and policy-visible state. Generated sequences
must use deterministic seeds and include insert, update, retract, duplicate
identity, missing identity, witness rewind, and unrelated-prefix cases.

## 6. Deferred Limits

This slice reuses existing per-operation candidate, binding, and Hit limits.
Aggregate live-state limits, rollback cost policy, and persistent runtime
retention limits are a separate follow-up OpenSpec gate before any public API
or production backend switch.
