# Change: Add Composite Equality Lookup M9.3.4

## Why

M9.3 and M9.3.3 can narrow a Join with one direct-path equality key. Common
multi-tenant and partitioned rules frequently require two or more equalities,
such as tenant plus business identifier. Indexing only the first key can leave
large buckets and unnecessary residual equality work.

M9.3.4 should combine a safe leading sequence of direct-path equality Joins
without changing predicate order, short-circuiting, strict errors, matching
order, resource limits, or execution ownership.

## What Changes

- Replace the optional single Lookup descriptor with an ordered list of Lookup
  components in the internal compiled Condition.
- Extract only the maximal leading sequence of safely indexable direct-path
  Join equalities.
- Build execution-local composite keys from existing string, boolean, and
  canonical numeric scalar keys.
- Fall back to the original ordered candidate scan if any component path or
  per-position key kind is unsafe.
- Keep every original predicate, including all indexed equalities, in the full
  evaluation sequence.
- Add compiler, matcher, integration, and Criterion coverage for composite keys.

## Impact

- Affected code: internal compiled model, compiler lookup extraction, and
  runtime matcher lookup keys.
- Affected tests and docs: Beta matcher tests, performance benchmarks, runtime
  architecture, and implementation roadmap.
- Public API, Canonical JSON Rule IR, expression semantics, and action behavior
  do not change.
- Lookup after an earlier non-indexable predicate, range indexes, and Rete-style
  incremental matching remain deferred.
