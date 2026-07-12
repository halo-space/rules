# Tasks: Internal Lifecycle Propagation M9.4.6

- [x] Add and strictly validate this OpenSpec change.
- [x] Correct roadmap references from the old M9.4.5 lifecycle label to
  M9.4.6.
- [x] Add runtime-owned revision and identity state while preserving stable
  FactHandle and insertion order.
- [x] Implement internal `update` and `retract` mutations with precondition
  errors and no partial state changes.
- [x] Add reverse dependency tracking for stored evaluations and frontiers;
  derive prefixes and terminal Hits from current state during snapshot.
- [x] Invalidate stale derivations before propagating an updated revision.
- [x] Rewind `exists` and `not` frontiers after witness update or retract.
- [x] Extend ScanOracle lifecycle replay and compare current Hits after every
  mutation.
- [x] Add deterministic lifecycle tests for joins, unrelated prefixes,
  cardinality witnesses, errors, ordering, and duplicate identities.
- [x] Add seeded randomized lifecycle differential tests.
- [x] Keep `Engine::execute` on the scan matcher and Network test-only.
- [x] Run focused and full verification.
