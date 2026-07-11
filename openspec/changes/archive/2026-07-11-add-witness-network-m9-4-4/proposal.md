# Change: Add Ordered Witness Network M9.4.4

## Why

M9.4.3 supports insert-only cardinality-one paths, but the candidate Network
still rejects `exists` and `not`. Quantified Patterns are not ordinary joins:
they do not expose a candidate binding, they stop at the first matching
candidate, and `not` can invalidate an already valid downstream path when a
new witness is inserted.

The scan matcher already defines these semantics. This slice extends the
test-only Network with ordered witness/frontier state and keeps ScanOracle as
the reference before lifecycle mutation or production integration is attempted.

## What Changes

- Accept `one`, `exists`, and `not` in ordered rule-local Network paths.
- Keep quantified candidates out of outgoing binding prefixes.
- Add execution-owned ordered frontier state per Rule, Pattern, and incoming
  bound-handle prefix.
- Advance a frontier only until its first witness or strict error.
- Activate `exists` downstream paths when a witness first appears.
- Invalidate `not` downstream paths logically when a witness first appears.
- Preserve Alpha-only reuse, Join scope, canonical settling, resource limits,
  and differential comparison with ScanOracle.
- Keep `Engine::execute` on the scan matcher.

## Impact

- The Network remains crate-internal, test-only, and insert-only.
- No public API, JSON Rule IR, action, Output, Plan Cache, or matcher-selection
  contract changes.
- No candidate from `exists` or `not` becomes visible to later Patterns,
  actions, or public bindings.
- Update/retract rewind, reverse-dependency cleanup, live-state limits, Beta
  lookup, and production integration remain deferred.
