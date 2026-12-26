# Change: Add a versioned external contract report

## Why

Public API compilation, JSON wire fields, error envelopes and minimum Rust
version are tested in separate places. A release review needs one report tied to
the exact crate versions so a passing workspace build cannot hide a published
surface drift.

## What changes

- Add a host script that runs the independent consumer tests by contract area.
- Emit a versioned JSON report containing exact package versions, declared
  minimum Rust versions, source type and per-area test results.
- Add an external error-envelope assertion and run the report in CI and release
  checks.

## Non-goals

- No runtime contract registry or telemetry dependency.
- No replacement for Rust integration tests.
- No compatibility aliases or automatic migration of wire fields.
