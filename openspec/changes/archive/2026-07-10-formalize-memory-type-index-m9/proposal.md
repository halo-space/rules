# Change: Formalize Memory Type Index M9

## Why

The matcher already groups input facts by type once per execution, but the
temporary index is owned by the matcher while `Context` separately owns the
facts. The index belongs to execution memory so future matcher phases can share
one authoritative fact lookup boundary.

## What Changes

- Add an internal `Memory` that owns input facts and a type-to-index lookup.
- Make `Context` own `Memory` instead of a bare fact vector.
- Make matcher candidate selection query `Memory` directly.
- Preserve fact order, binding order, cardinality, and action semantics.
- Keep Memory execution-local and separate from Plan Cache.

## Impact

- Pattern candidate lookup remains proportional to facts of the required type.
- Matcher no longer owns or rebuilds indexing logic.
- There is no public API or rule behavior change.
