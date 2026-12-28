# Tasks: Incremental Matching M9.4

- [x] Add and strictly validate the M9.4 architecture OpenSpec.
- [x] Review and accept Fact lifecycle, ownership, ordering, and action
  boundaries before implementation.
- [x] Create an implementation OpenSpec for stable Fact handles and a
  differential matcher harness.
- [x] Complete M9.4.1 stable Fact handles and the scan oracle harness.
- [x] Create an implementation OpenSpec for insert-only stateless network
  propagation.
- [x] Complete M9.4.2 test-only insert Alpha network and scan differential.
- [x] Create and strictly validate an implementation OpenSpec for multi-Pattern
  mode `one`
  and ordered Join propagation.
- [x] Complete M9.4.3 test-only ordered multi-Pattern and Join propagation.
- [x] Create and strictly validate an implementation OpenSpec for ordered
  `exists` and `not` witness
  propagation.
- [x] Complete M9.4.4 test-only ordered `exists` and `not` frontier propagation.
- [x] Create an implementation OpenSpec for internal update and retract
  propagation with stale-Hit invalidation.
- [x] Define aggregate live network-state limits before exposing persistent
  state.
- [x] Add parity, randomized lifecycle, and deterministic-order tests.
- [x] Add cold stateless and localized mutation Criterion baselines.
- [x] Review measured Rete/Phreak optimizations before adopting lazy or segment
  scheduling.
- **Withdrawn.** The proposed replacement of the scan matcher was cancelled.
  The decision to retire incremental matching keeps the scan matcher as the
  sole production path.
- [x] Synchronize canonical architecture and roadmap documentation.
- [x] Run full Rust and OpenSpec validation before implementation is archived.
