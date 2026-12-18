# Separate execution responsibilities

## Why

The engine repeats terminal notifications at several exit points. The runtime
context also builds outputs, charges bytes and keeps duplicate counters.
Expression scopes can carry bounds without a call budget. Flow decisions
perform configuration and error translation inside several other operations.

## What Changes

Address P5.1–P5.5. Separate run orchestration, output accounting and observation.
Share one mandatory expression budget per phase. Isolate Flow decision config
and provenance. Review public names and wire formats before any rename.
Check the independent consumer on the declared Rust minimum as well as stable.
