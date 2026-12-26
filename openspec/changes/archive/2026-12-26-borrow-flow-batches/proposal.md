# Borrow Flow batch inputs for preflight

## Why

A host that retains messages or per-item variables for execution must clone
them just to use batch admission. Besides extra allocations, cloning unchecked
deep JSON can recurse before the existing depth checks run.

## What Changes

- Accept borrowed messages, complete inputs, variable/message pairs and views
  alongside existing owned conversions in `Runner::check_batch`.
- Reuse single-item admission on demand and keep execution owned.
- Verify error order, isolation, early termination, host conversions and reuse
  in tests, consumer checks and an allocation comparison.

## Impact

- Affected specs: api, flow-runtime
- Affected code: Flow preflight, host examples, tests and integration docs
