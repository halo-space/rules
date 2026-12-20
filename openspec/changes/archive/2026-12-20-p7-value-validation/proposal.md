# Change: Add structured definition validation

## Why

Text and owned JSON definitions already have matching compile behavior, but only
text definitions have a validation-only API. Hosts that build a `serde_json::Value`
must compile and discard an `Engine` just to validate configuration.

## What changes

- Add `Compiler::validate_value` for custom functions and explicit limits.
- Add `Engine::validate_value` for the default compiler path.
- Reuse the existing Value preparation and compilation path without creating a
  reusable engine or changing duplicate-key semantics.
- Add parity tests for valid, invalid, and limited structured definitions.

## Scope

This change adds validation entry points only. It does not add builders or
change compilation, execution, or JSON parsing behavior.
