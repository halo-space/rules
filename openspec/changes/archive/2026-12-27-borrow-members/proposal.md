# Borrow evaluated list members

## Why

Resolving a constructed list as owned JSON copies borrowed fields before the first membership comparison. Repeating a wide field in a short expression can allocate many times its input size.

## What Changes

- Measure allocations, extra peak live bytes and latency separately for first, last and absent members, using list.contains as a control.
- Search already evaluated operands directly for in and not in, sharing ordered comparison with list.contains.
- Preserve all evaluation, error, short-circuit and resource boundaries. No public API or wire changes.

## Impact

Expression comparison, focused regressions, a host-only benchmark and documentation.
