## Why

M9.4.7 measurements reject the candidate Network for production because every
mutation clones the complete `State`, clears every derived record, and replays
all live Facts. The existing reverse invalidation proves lifecycle semantics but
does not reduce mutation work while `rebuild()` discards unaffected paths.

## What Changes

- Replace whole-State transactional clones with exact Memory rollback and
  moved, path-scoped derived-state checkpoints.
- Select affected rule paths from immutable Fact-type topology and rebuild only
  paths that reference the inserted, updated, or retracted Fact type.
- Add bulk state loading that validates and indexes the complete Fact batch,
  then builds each path once instead of calling transactional insert repeatedly.
- Charge propagation candidate visits during bulk load and lifecycle mutations,
  across all affected paths in canonical rule order.
- Preserve stable handles, revisions, canonical errors, ordering, quantified
  short-circuiting, live-state limits, and exact rollback on every failure.
- Split lifecycle mutation, propagation, and state storage into separate files.
- Re-run cold and mutation Criterion baselines before any production matcher
  switch.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `architecture`: Derived state is replaced by affected rule path rather than
  globally cleared after every mutation.
- `matcher`: Bulk load and lifecycle mutations preserve scan parity while
  recomputing only Fact-type-dependent paths.
- `performance`: Benchmarks distinguish unrelated-path scaling from affected
  path work and record the new cold and mutation baselines.
- `resource-limits`: Candidate-visit limits apply during propagation, and
  lifecycle rollback remains exact without cloning the complete State.

## Impact

- Internal `runtime/network` ownership and test-only benchmark support change;
  `Engine::execute` remains on the scan matcher.
- No public stateful API, backend selector, Rule IR field, Output field, or
  compatibility alias is added.
- The paused `flows` crate and its OpenSpec are outside this change.
