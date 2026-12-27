## Evaluation

Retain already evaluated operands rather than expression trees. Array
constructors and argument collectors keep references to immutable data.
Nested constructed arrays preserve those references. Calls are still invoked
once in source order. Whole argument lists are materialized only at the host
boundary. Variable stores still charge complete owned projections.

## Budget

One evaluation stack owns a live budget for earlier values held across
evaluation of another operand. Each frame reserves on push and releases on
pop. Partial groups carry the sum of already accepted owned data. A completed
deferred array adds its own brackets and commas when suspended as an operand.
Each owned JSON leaf pays its compact length. Borrowed leaves pay zero.
Reusing a child in a larger group transfers the charge without duplication.

A trial 64 MiB default changed the first error in a chain holding 79 owned
strings. Use usize::MAX to leave the independent cap disabled by default.
A host can set a finite cap such as 64 MiB for genuinely owned data.
Configuration is separate for static preparation and runs.
The compile setting participates in plan cache keys. The run setting does not.

## Error order

Check array depth, argument/value bytes and other existing producer checks
before suspension. Only check pending bytes when another expression will
actually run. Never pre-evaluate later arguments or type-check a call early.
The new failure is a limit error with the current source path. The original
first failed write for other byte limits must remain observable.

## Limits of accounting

This counts compact bytes, not allocator overhead, capacity, the current
result, host allocations, or stored variables. Existing limits continue to
cover those value boundaries. No parallel evaluation, caching of function
results or replay of an expression is introduced.
