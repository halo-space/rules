# Change: Retire the experimental incremental matcher

## Why

The second matcher duplicates ordering, budgeting and expression semantics without a public use case. Its persistent state and rollback tests add work to changes in the stateless engine.

## What changes

- Remove incremental state, its internal-bench feature, hidden API and lifecycle and order benchmarks.
- Keep stateless matching, its per-execution indexes and public outputs intact.
- Protect observable behavior through independent expected results and keep historical measurements with their source revision.
