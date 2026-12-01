## Specification

- [x] Add and strictly validate the execution contract, diagnostics, limits,
  and statistics deltas.

## Implementation

- [x] Add structured error location metadata.
- [x] Add aggregate compilation and output limits.
- [x] Add execution-local statistics and expose them on `Decision`.
- [x] Make action execution commit only after successful completion.
- [x] Add focused regression tests for limits, diagnostics, statistics, and
  failure atomicity.
- [x] Update README and runtime documentation.

## Verification

- [x] Run `cargo fmt --all -- --check`.
- [x] Run Clippy with warnings denied for library and binary targets.
- [x] Run workspace tests and docs with warnings denied.
- [x] Run `openspec validate --all --strict`.
- [x] Run `git diff --check`.
