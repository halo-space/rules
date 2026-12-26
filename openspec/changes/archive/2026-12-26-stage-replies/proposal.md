# Reduce work after staged replies exceed the byte limit

## Why

Parallel groups measure all replies, including the tail of a large emission,
and sort retained replies even when no dispatch is possible. A naive early
return can hide an invalid message, change the reported total or skip peers.

## What Changes

- Measure overflow cost separately from construction of component outputs.
- Stop retaining and ordering results that cannot dispatch. Reduce repeated
  traversals while preserving the exact total for the limit diagnostic.
- Cover mixed valid and invalid emissions, settlement and safe destruction.

## Impact

Private Flow staging and measurement only. No public API, limit, error,
observer, cancellation or serial dispatch changes.
