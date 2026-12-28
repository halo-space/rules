# Run rule cases outside the engine

## Why

A well-formed rule can still select the wrong orders or render the wrong
command. A host needs a repeatable way to check those results before rollout.

## What changes

- Add an independent, unpublished Rust CLI under tools/cases. Use the current
  library's public APIs and keep the production crates unchanged.
- Read a rule file and a suite of named cases. Compile once using explicit,
  deterministic function stubs. Execute each applicable input once.
- Report ordered assertions and structured errors with a machine-readable
  summary and a failing process status for CI.
