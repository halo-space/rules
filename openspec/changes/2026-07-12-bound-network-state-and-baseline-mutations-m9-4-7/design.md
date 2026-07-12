# Design: Bounded Network State and Mutation Baselines M9.4.7

## 1. Limit Categories

`Limits` owns three independent aggregate boundaries:

- `max_network_evaluations`: cached candidate evaluation records;
- `max_network_frontiers`: quantified frontier records;
- `max_network_dependencies`: reverse-index edges from handles to stored
  evaluations or frontiers.

The counters describe current live state, not cumulative work. Existing
`max_candidate_visits`, `max_bindings`, and `max_hits` continue to bound one
settling operation.

## 2. Transactional Mutation

Construction and every insert, update, or retract run against a checkpoint of
runtime-owned state. Before a state-growing record is committed, the relevant
aggregate limit is checked with overflow-safe arithmetic. Any validation,
allocation, propagation, or limit error restores the exact pre-operation
checkpoint. No valid record is evicted and no partial mutation is exposed.

## 3. Accounting Ownership

The module that owns each collection owns its accounting:

- State owns evaluation and frontier counts;
- Dependencies owns reverse-edge counts;
- Memory continues to own live Fact count and stable slots.

Replacing an existing record does not consume another unit. Clearing stale
records before update may release capacity for the new revision.

## 4. Benchmark Boundary

Criterion needs a separate crate target and therefore cannot access
`pub(crate)` Network types. A non-default `internal-bench` feature exposes a
`#[doc(hidden)]` harness with scenario-level operations only. It does not
expose topology nodes, caches, or mutation internals and is excluded from
normal builds.

Fixtures are built outside timed iterations. Benchmarks compare:

- cold public scan execution;
- cold internal Network load plus snapshot;
- one localized internal update or retract on an existing state;
- full scan recomputation after the equivalent mutation.

## 5. Acceptance

This slice establishes measurements, not a production performance claim.
Results must be documented before choosing lazy propagation, segment linking,
or replacing the scan matcher.
