# Borrow membership operands

## Why

With 128 reads of a 256-item numeric payload, standalone checks measured
about 228 microseconds for value bounds and 77 for copying and dropping.
Comparing the first element took about one microsecond. Even a first hit
repeated work proportional to the whole list for every candidate.

## What Changes

- Borrow JSON operands for read-only evaluation. Materialize owned values
  where required by results, lazy slots, constructed arrays and call arguments.
- Reuse one successful whole-array check for an identical immutable value in
  the current scope. Keep checks lazy and preserve operand and error order.
- Extend the host comparison sample and verify limits and short-circuiting.

## Impact

No public API, schema, default, equality rule or new dependency. No mutable
state is added to compiled plans or the shared plan cache.
