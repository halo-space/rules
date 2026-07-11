# Change: Add Stable Fact Handles and Scan Oracle M9.4.1

## Why

The current runtime stores bindings as raw usize positions into the Fact
vector. That is sufficient for one immutable stateless scan, but it makes the
future lifecycle model depend on collection layout. Retraction, update, and
network memories need an identity that does not change when storage is
reordered or compacted.

M9.4.1 establishes that internal identity and the correctness harness needed
before an incremental matcher is introduced. The existing scan matcher remains
the production implementation and the differential oracle in this slice.

## What Changes

- Add an internal opaque FactHandle assigned in input order for one Memory.
- Store type indexes and matcher bindings as handles rather than raw vector
  positions.
- Resolve handles through Memory so matcher and executor no longer index Facts
  directly from binding values.
- Add crate-internal test support for canonical match snapshots and a scan
  oracle that can replay insert, update, and retract fixture operations by
  rebuilding a stateless Fact snapshot.
- Add focused tests for handle resolution, order preservation, and oracle
  snapshot equivalence.

## Impact

- Public Fact, Output, JSON Rule IR, and Engine::execute APIs do not change.
- Matching, short-circuiting, strict errors, hit policy, action behavior,
  limits, and output order must remain unchanged.
- No persistent runtime, network node, update/retract production method,
  Matcher trait, compatibility alias, or second production matcher is added.
- FactHandle is an internal identity; its representation and future revision
  metadata remain unavailable to callers.
