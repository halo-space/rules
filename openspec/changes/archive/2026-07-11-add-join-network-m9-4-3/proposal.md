# Change: Add Ordered Join Network M9.4.3

## Why

M9.4.2 proves insert routing and Alpha-only single-Pattern matching. The next
semantic boundary is multi-Fact matching: a later Pattern must evaluate against
the bindings produced by earlier Patterns, and a newly inserted Fact may
complete tuples in either an earlier or a later Pattern position.

This slice must extend the candidate network without changing production
execution. It uses ordered, rule-local propagation and the scan oracle as the
reference. Beta lookup optimization, exists/not support, and lifecycle
invalidation remain separate decisions.

## What Changes

- Extend the test-only Network topology from one Alpha path to ordered
  rule-local Pattern paths.
- Support any number of Patterns when every Pattern has cardinality one.
- Propagate an inserted Fact through every eligible Pattern position and create
  only combinations containing that new handle.
- Evaluate Alpha and Join predicates in source order with previous bindings in
  scope.
- Deduplicate prefix and terminal evaluations by rule, Pattern position, and
  ordered handle tuple.
- Settle stored evaluations in canonical rule, Pattern, tuple, candidate order
  and compare multi-Fact snapshots with ScanOracle.
- Continue to reject exists/not and keep Engine::execute on the scan matcher.

## Impact

- The candidate Network remains crate-internal and test-only.
- No public API, JSON Rule IR, Plan Cache, action behavior, or production
  matcher selection changes.
- M9.4.2's single-Pattern restriction is narrowed: multi-Pattern cardinality-one
  rules become supported; exists/not and lifecycle mutation remain deferred.
- No Beta equality lookup or Rete node sharing is introduced in this slice.
