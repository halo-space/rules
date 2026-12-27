# Borrow arrays for equality

## Why

Equality and inequality materialize completed literal arrays as JSON. Repeating a
large borrowed field can allocate a separate copy for every occurrence on both
sides, even when the lengths or first elements differ.

## What Changes

- Measure complete executions before changing the comparator.
- Compare completed operands through the borrowed traversal already used by
  membership, keeping the direct JSON comparison path.
- Cover evaluation order, strict errors, limits and short-circuiting in tests.

## Impact

The change is internal to expression comparison. No public API, setting, wire
format, host callback contract or budget changes.
