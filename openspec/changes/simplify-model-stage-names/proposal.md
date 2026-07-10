# Change: Simplify Model Stage Names

## Why

Internal entities repeat their pipeline stage in both module and type names,
for example `compiled::CompiledPattern`. This conflicts with the established
rule that pipeline stages are `Raw`, `Typed`, `Compiled`, and `Plan`, while
domain entities remain `Rule`, `Pattern`, and `Action`.

## What Changes

- Rename stage entities to module-qualified `Rule`, `Pattern`, and `Action`.
- Keep root stage names `Raw`, `Typed`, `Compiled`, and `Plan` unchanged.
- Remove flattened stage-prefixed entity re-exports.
- Align runtime helper names and implementation documentation.
- Normalize public `ErrorCode` variants to natural Rust names.
- Add no compatibility aliases for the old internal names.

## Impact

- Engine, Fact, Output, and JSON Rule IR contracts remain unchanged.
- Public `ErrorCode` variant names change directly while the crate is
  pre-release.
- Internal signatures make stage ownership explicit through module paths.
- Future compiled condition types can live under `compiled` without repeating
  the stage prefix.
