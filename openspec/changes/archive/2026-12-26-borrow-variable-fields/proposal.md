# Borrow immutable variable fields

## Why

Reading one 64 KiB fact field through 48 distinct variables currently keeps
48 string copies alive. Direct aliases already share a slot, but independent
paths are checked separately and then always cloned on first use.

## What Changes

- Preserve immutable fact and prepared payload references in lazy slots.
- Keep different declarations independent, including projections, diagnostics,
  host calls and per-value checks. Retain owned storage for computed data.
- Compare peak allocation and execution time against the existing evaluator.
  Keep public APIs, limits, wire formats, and candidate and action scope intact.
