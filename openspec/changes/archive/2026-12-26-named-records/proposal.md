# Require named definition records

## Why

Serde can construct a named Rust struct from a positional JSON array. The
accepted input then depends on Rust field order. A positional pattern or node
can even compile successfully, while malformed entries can report a synthetic
index inside a record.

## What Changes

- Require objects at the roots and record positions of the rule and Flow schemas.
- Report the record's original path and preserve the nested rule cause in Flow.
- Leave lists, template contents, metadata values and component configuration
  under the control of their existing schemas.

## Impact

Previously accepted positional records will fail compilation. No public Rust
API, dependency, error code or wire field is added.
