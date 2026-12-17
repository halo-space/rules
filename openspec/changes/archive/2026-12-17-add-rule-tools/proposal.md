# Rule tools and pure functions

## Why

Applications need to validate definitions, see what they depend on and explain why rules were skipped. Host-defined pure transformations should work without embedding business services in the engine.

## What Changes

Implement P4 in docs/issues.md with explicit validation, inspection and single-pass explanation. Add a caller-owned compiler with a local function registry, compile-time name and arity checks and bounded execution. Keep the default engine, decision schema, observer and host-owned side effects unchanged.
