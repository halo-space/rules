# Change: Add Numeric Equality Lookup M9.3.3

## Why

M9.3 narrows direct-path equality Joins for string and boolean keys, but numeric
business keys still scan every candidate for every partial binding. Numeric
lookup cannot use a naive float conversion because the expression evaluator
preserves exact integer/float comparison semantics at JSON integer boundaries.

M9.3.3 should index numeric equality joins while retaining the evaluator's
existing equality, error, ordering, resource-limit, and execution-isolation
contracts.

## What Changes

- Define one crate-internal canonical numeric equality key in the expression
  layer and reuse it from the matcher.
- Extend execution-local Join lookup buckets to homogeneous numeric keys.
- Make signed integers, unsigned integers, and exactly equal integral floats
  share a lookup key without losing large-integer precision.
- Fall back to ordered scanning whenever a lookup key cannot preserve normal
  expression semantics.
- Add numeric lookup behavior tests and an indexed-number versus numeric
  fallback Criterion comparison.
- Synchronize matcher architecture, benchmark, and roadmap documentation.

## Impact

- Affected code: expression numeric semantics and runtime matcher lookup keys.
- Affected tests and docs: Beta matcher tests, resource-limit fixtures,
  Criterion matcher benchmarks, runtime architecture, and implementation plans.
- Public API, Canonical JSON Rule IR, compiled Lookup descriptors, matching
  order, and execution ownership do not change.
- Composite keys, range lookup, and Rete-style incremental matching remain
  deferred.
