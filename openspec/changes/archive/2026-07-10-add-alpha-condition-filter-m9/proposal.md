# Change: Add Alpha Condition Filter M9.2

## Why

The matcher already narrows candidates by fact type, but it evaluates every
pattern condition once for each partial binding. Conditions that depend only on
the current fact do not need that repeated work.

## What Changes

- Classify compiled pattern conditions as Alpha or Join from their binding
  references.
- Evaluate Alpha conditions against candidate facts before binding expansion.
- Reuse Alpha results within one rule match while preserving candidate order and
  cardinality semantics.
- Keep Join conditions on the existing partial-binding evaluation path.
- Document Beta indexes, predicate splitting, incremental matching, and reusable
  Alpha networks as later work.

## Impact

- Affected code: compiled model, compiler, runtime matcher, matcher tests.
- Affected docs: runtime architecture and implementation roadmap.
- Public API and Canonical JSON Rule IR remain unchanged.
- Plan Cache continues to store only compiled plans, never fact-dependent Alpha
  results.
